//! The engine: find the files, give each to a thread, run every rule over it in one walk, and
//! collect what they report.
//!
//! There is no cache and no state between runs. A run is: list the files; each worker thread takes
//! the next file, reads it into a buffer it reuses, lexes and parses it into arrays it reuses, and
//! walks the tree once, calling the rules that asked for each node kind (for XML, each element and
//! attribute name). Checks that need the whole project note facts as the files go by and read them
//! once at the end. Memory is what one thread needs for its largest file, times the threads, plus
//! the findings and the facts.

use crate::config::{Config, RuleState};
use crate::glob::glob_match;
use crate::kotlin::{KtFile, KtWorkspace, K};
use crate::project::{Project, ProjectSink};
use crate::rules::android;
use crate::rules::{name_hash, FactBuf, IdHash, Origin, Registry, RuleMeta, Severity, Sink, Str, XmlKind};
use crate::xml::{XmlDoc, XmlFile};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileKind {
    Kotlin,
    /// A Gradle Kotlin script (`build.gradle.kts`, `settings.gradle.kts`).
    Gradle,
    Xml(XmlKind),
    /// A resource that is not XML (an image, a font): it exists, and that is all lintel reads.
    Asset,
}

pub struct SourceFile {
    /// Path relative to the root, with `/` separators.
    pub rel: String,
    pub kind: FileKind,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: u16,
    pub file: u32,
    pub line: u32,
    pub col: u32,
    pub msg: String,
    /// Hash of the reported line's text with its whitespace removed: what makes a finding
    /// recognisable in the baseline after the lines above it have moved.
    pub anchor: u32,
}

#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub kotlin_files: u32,
    pub xml_files: u32,
    pub gradle_files: u32,
    pub bytes: u64,
    pub lines: u64,
    pub syntax_errors: u32,
    pub files_with_syntax_errors: u32,
    pub facts: u32,
}

impl Stats {
    fn add(&mut self, s: &Stats, facts: usize) {
        self.kotlin_files += s.kotlin_files;
        self.xml_files += s.xml_files;
        self.gradle_files += s.gradle_files;
        self.bytes += s.bytes;
        self.lines += s.lines;
        self.syntax_errors += s.syntax_errors;
        self.files_with_syntax_errors += s.files_with_syntax_errors;
        self.facts += facts as u32;
    }
}

/// A piece of work: a directory to list, or a few files to check.
enum Task {
    Dir(String),
    Files(Vec<(u32, SourceFile)>),
}

struct QueueState {
    tasks: Vec<Task>,
    /// Threads holding a task: while any is, more tasks may still appear.
    active: usize,
}

struct Queue {
    state: Mutex<QueueState>,
    ready: Condvar,
}

impl Queue {
    /// The next task, waiting for one while other threads may still produce some; `None` when
    /// there is nothing left and nobody working.
    fn take(&self) -> Option<Task> {
        let mut q = self.state.lock().unwrap();
        loop {
            // Last in, first out: a thread tends to continue in the directory it just listed.
            if let Some(t) = q.tasks.pop() {
                q.active += 1;
                return Some(t);
            }
            if q.active == 0 {
                self.ready.notify_all();
                return None;
            }
            q = self.ready.wait(q).unwrap();
        }
    }

    /// Hand in the tasks a finished task produced.
    fn finish(&self, found: &mut Vec<Task>) {
        let mut q = self.state.lock().unwrap();
        q.active -= 1;
        let n = found.len();
        q.tasks.append(found);
        if n > 1 || (n == 0 && q.active == 0 && q.tasks.is_empty()) {
            self.ready.notify_all();
        } else if n == 1 {
            self.ready.notify_one();
        }
    }
}

pub struct Run {
    pub files: Vec<SourceFile>,
    pub findings: Vec<Finding>,
    pub stats: Stats,
    pub metas: Vec<&'static RuleMeta>,
    /// Each rule's severity, after configuration.
    pub severities: Vec<Severity>,
}

/// What listing the project's files found.
pub struct Discovery {
    pub files: Vec<SourceFile>,
    /// Directories holding a Gradle build file, relative to the root, sorted.
    pub modules: Vec<String>,
    pub has_version_catalog: bool,
}

pub struct Engine {
    pub cfg: Config,
    pub registry: Registry,
    pub metas: Vec<&'static RuleMeta>,
    pub states: Vec<RuleState>,
    /// For each Kotlin node kind, who wants it: a detekt rule (its index) or a lint check (the
    /// number of detekt rules plus its index).
    dispatch: Vec<Vec<u16>>,
    /// The same for Gradle scripts (lint checks only; stored as check indices).
    gradle_dispatch: Vec<Vec<u16>>,
    /// Active detekt rules.
    kt_active: Vec<u16>,
    /// Per lint check: the index of its first issue among the metas.
    issue_base: Vec<u16>,
    /// Per lint check: whether any of its issues is active.
    check_active: Vec<bool>,
    /// Per lint check: the kinds of XML file it looks at, as bits.
    xml_mask: Vec<u32>,
    elem_map: HashMap<u64, Vec<u16>, IdHash>,
    elem_all: Vec<u16>,
    attr_map: HashMap<u64, Vec<u16>, IdHash>,
    attr_all: Vec<u16>,
    xml_file_checks: Vec<u16>,
    kt_file_checks: Vec<u16>,
    project_checks: Vec<u16>,
    any_gradle: bool,
    /// The distinct (excludes, includes) path scopes among the active rules, and each rule's.
    /// Hundreds of rules share a handful of scopes, so a file is matched against each scope once,
    /// not against each rule's globs.
    scopes: Vec<(Vec<String>, Vec<String>)>,
    rule_scope: Vec<u16>,
    /// `LINTEL_SLOW_MS=n`: name each file that takes longer than this to check, on stderr.
    slow_ms: Option<u128>,
    /// The root as text, for `KtFile::root`.
    root_str: String,
}

const SKIP_DIRS: &[&str] = &["build", "node_modules", "Pods", "DerivedData"];

impl Engine {
    pub fn new(cfg: Config) -> Engine {
        let mut registry = Registry::all();
        // Custom rule packs; `Config` users load them once first (`custom::load`) to report errors.
        for p in &cfg.rule_packs {
            if let Ok(pack) = crate::custom::load(p) {
                registry.kt.extend(pack.kt);
                registry.checks.extend(pack.checks);
            }
        }
        let metas = registry.metas();
        let states: Vec<RuleState> = metas.iter().map(|m| cfg.rule_state(m)).collect();
        let kt_count = registry.kt.len();
        for (i, r) in registry.kt.iter_mut().enumerate() {
            if states[i].active {
                let rc = cfg.rule_config(metas[i]);
                r.configure(&rc);
            }
        }
        let mut issue_base = Vec::with_capacity(registry.checks.len());
        let mut check_active = Vec::with_capacity(registry.checks.len());
        let mut next = kt_count;
        for c in registry.checks.iter_mut() {
            let n = c.issues().len();
            issue_base.push(next as u16);
            let active = states[next..next + n].iter().any(|s| s.active);
            check_active.push(active);
            if active {
                let rc = cfg.rule_config(metas[next]);
                c.configure(&rc);
            }
            next += n;
        }
        let mut dispatch: Vec<Vec<u16>> = (0..256).map(|_| Vec::new()).collect();
        let mut gradle_dispatch: Vec<Vec<u16>> = (0..256).map(|_| Vec::new()).collect();
        let mut kt_active = Vec::new();
        for (i, r) in registry.kt.iter().enumerate() {
            if !states[i].active {
                continue;
            }
            kt_active.push(i as u16);
            for &k in r.kinds() {
                dispatch[k as usize].push(i as u16);
            }
        }
        let mut xml_mask = vec![0u32; registry.checks.len()];
        let mut elem_map: HashMap<u64, Vec<u16>, IdHash> = HashMap::default();
        let mut attr_map: HashMap<u64, Vec<u16>, IdHash> = HashMap::default();
        let (mut elem_all, mut attr_all) = (Vec::new(), Vec::new());
        let (mut xml_file_checks, mut kt_file_checks, mut project_checks) = (Vec::new(), Vec::new(), Vec::new());
        let mut any_gradle = false;
        for (i, c) in registry.checks.iter().enumerate() {
            if !check_active[i] {
                continue;
            }
            let ci = i as u16;
            for &k in c.kinds() {
                dispatch[k as usize].push((kt_count + i) as u16);
            }
            for &k in c.gradle_kinds() {
                gradle_dispatch[k as usize].push(ci);
                any_gradle = true;
            }
            if c.wants_kt_file() {
                kt_file_checks.push(ci);
            }
            for &k in c.xml_kinds() {
                xml_mask[i] |= 1 << k as u32;
            }
            if xml_mask[i] != 0 {
                for &name in c.elements() {
                    if name == "*" {
                        elem_all.push(ci);
                    } else {
                        elem_map.entry(name_hash(name.as_bytes())).or_default().push(ci);
                    }
                }
                for &name in c.attributes() {
                    if name == "*" {
                        attr_all.push(ci);
                    } else {
                        attr_map.entry(name_hash(name.as_bytes())).or_default().push(ci);
                    }
                }
                if c.wants_xml_file() {
                    xml_file_checks.push(ci);
                }
            }
            if c.wants_project() {
                project_checks.push(ci);
            }
        }
        let root_str = cfg.root.to_string_lossy().into_owned();
        let mut scopes: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        let mut rule_scope = Vec::with_capacity(states.len());
        for st in &states {
            if !st.active {
                rule_scope.push(0);
                continue;
            }
            let at = scopes.iter().position(|(ex, inc)| *ex == st.excludes && *inc == st.includes).unwrap_or_else(|| {
                scopes.push((st.excludes.clone(), st.includes.clone()));
                scopes.len() - 1
            });
            rule_scope.push(at as u16);
        }
        Engine {
            cfg,
            registry,
            metas,
            states,
            dispatch,
            gradle_dispatch,
            kt_active,
            issue_base,
            check_active,
            xml_mask,
            elem_map,
            elem_all,
            attr_map,
            attr_all,
            xml_file_checks,
            kt_file_checks,
            project_checks,
            any_gradle,
            scopes,
            rule_scope,
            slow_ms: std::env::var("LINTEL_SLOW_MS").ok().and_then(|v| v.parse().ok()),
            root_str,
        }
    }

    /// Every file under the root that a rule could look at, sorted by path.
    pub fn discover(&self) -> Discovery {
        let mut d = Discovery { files: Vec::new(), modules: Vec::new(), has_version_catalog: false };
        let mut rel = String::new();
        let want_assets = !self.project_checks.is_empty();
        self.walk(&self.cfg.root, &mut rel, &mut d, want_assets);
        d.files.sort_by(|a, b| a.rel.cmp(&b.rel));
        d.modules.sort();
        d.has_version_catalog = self.cfg.root.join("gradle/libs.versions.toml").is_file();
        d
    }

    fn walk(&self, dir: &Path, rel: &mut String, d: &mut Discovery, want_assets: bool) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name();
            let Some(name) = name.to_str() else { continue };
            let Ok(ft) = e.file_type() else { continue };
            let len = rel.len();
            if !rel.is_empty() {
                rel.push('/');
            }
            rel.push_str(name);
            if ft.is_dir() {
                if !(name.starts_with('.') || SKIP_DIRS.contains(&name)) {
                    self.walk(&e.path(), rel, d, want_assets);
                }
            } else {
                if name == "build.gradle.kts" || name == "build.gradle" {
                    d.modules.push(rel[..len].to_string());
                }
                if let Some(kind) = classify(rel, name) {
                    if (kind != FileKind::Asset || want_assets) && self.wanted(rel) {
                        d.files.push(SourceFile { rel: rel.clone(), kind });
                    }
                }
            }
            rel.truncate(len);
        }
    }

    fn wanted(&self, rel: &str) -> bool {
        let b = rel.as_bytes();
        if self.cfg.exclude.iter().any(|g| glob_match(g.as_bytes(), b)) {
            return false;
        }
        self.cfg.include.is_empty() || self.cfg.include.iter().any(|g| glob_match(g.as_bytes(), b))
    }

    /// Check the project: list its files and check them, both at once and on every core. A
    /// thread that reads a directory hands its sub-directories and its files to whichever
    /// threads are free, so no file waits for the listing to finish.
    pub fn run(&self) -> Run {
        let threads = self.threads();
        let want_assets = !self.project_checks.is_empty();
        let queue = Queue { state: Mutex::new(QueueState { tasks: vec![Task::Dir(String::new())], active: 0 }), ready: Condvar::new() };
        let next_id = AtomicU32::new(0);
        let mut parts = Vec::new();
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for _ in 0..threads {
                let (queue, next_id) = (&queue, &next_id);
                let handle = std::thread::Builder::new()
                    .stack_size(32 << 20)
                    .spawn_scoped(scope, move || {
                        let mut w = Worker::new(self);
                        let mut seen: Vec<(u32, SourceFile)> = Vec::new();
                        let mut modules: Vec<String> = Vec::new();
                        let mut found: Vec<Task> = Vec::new();
                        while let Some(task) = queue.take() {
                            match task {
                                Task::Dir(rel) => {
                                    self.list(&rel, want_assets, next_id, &mut found, &mut modules);
                                    queue.finish(&mut found);
                                }
                                Task::Files(batch) => {
                                    for (id, file) in batch {
                                        w.check(id, &file);
                                        seen.push((id, file));
                                    }
                                    queue.finish(&mut found);
                                }
                            }
                        }
                        (w.findings, w.stats, w.sink.facts, seen, modules)
                    })
                    .expect("spawn worker");
                handles.push(handle);
            }
            for h in handles {
                parts.push(h.join().expect("worker panicked"));
            }
        });
        // Files were numbered as they were met; put them in path order and renumber, so that
        // nothing in the result depends on which thread met what first.
        let count = next_id.load(Ordering::Relaxed) as usize;
        let mut slots: Vec<Option<SourceFile>> = (0..count).map(|_| None).collect();
        let mut modules = Vec::new();
        let mut findings = Vec::new();
        let mut stats = Stats::default();
        let mut fact_bufs = Vec::new();
        for (f, s, facts, seen, m) in parts {
            findings.extend(f);
            stats.add(&s, facts.facts.len());
            fact_bufs.push(facts);
            modules.extend(m);
            for (id, file) in seen {
                slots[id as usize] = Some(file);
            }
        }
        let mut order: Vec<u32> = (0..count as u32).filter(|&i| slots[i as usize].is_some()).collect();
        order.sort_unstable_by(|&a, &b| slots[a as usize].as_ref().unwrap().rel.cmp(&slots[b as usize].as_ref().unwrap().rel));
        let mut rank = vec![u32::MAX; count];
        for (r, &id) in order.iter().enumerate() {
            rank[id as usize] = r as u32;
        }
        let files: Vec<SourceFile> = order.iter().map(|&id| slots[id as usize].take().unwrap()).collect();
        for f in &mut findings {
            f.file = rank[f.file as usize];
        }
        for b in &mut fact_bufs {
            for f in &mut b.facts {
                f.file = rank[f.file as usize];
            }
        }
        modules.sort();
        let has_version_catalog = self.cfg.root.join("gradle/libs.versions.toml").is_file();
        self.conclude(files, modules, has_version_catalog, findings, stats, fact_bufs)
    }

    fn threads(&self) -> usize {
        if self.cfg.threads > 0 {
            self.cfg.threads
        } else {
            std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
        }
    }

    /// Read one directory: its sub-directories and its files, in runs of a few, become tasks.
    fn list(&self, dir: &str, want_assets: bool, next_id: &AtomicU32, found: &mut Vec<Task>, modules: &mut Vec<String>) {
        const BATCH: usize = 8;
        let path = if dir.is_empty() { self.cfg.root.clone() } else { self.cfg.root.join(dir) };
        let Ok(rd) = std::fs::read_dir(&path) else { return };
        let mut batch: Vec<(u32, SourceFile)> = Vec::new();
        for e in rd.flatten() {
            let name = e.file_name();
            let Some(name) = name.to_str() else { continue };
            let Ok(ft) = e.file_type() else { continue };
            let mut rel = String::with_capacity(dir.len() + 1 + name.len());
            if !dir.is_empty() {
                rel.push_str(dir);
                rel.push('/');
            }
            rel.push_str(name);
            if ft.is_dir() {
                if !(name.starts_with('.') || SKIP_DIRS.contains(&name)) {
                    found.push(Task::Dir(rel));
                }
                continue;
            }
            if name == "build.gradle.kts" || name == "build.gradle" {
                modules.push(dir.to_string());
            }
            if let Some(kind) = classify(&rel, name) {
                if (kind != FileKind::Asset || want_assets) && self.wanted(&rel) {
                    batch.push((next_id.fetch_add(1, Ordering::Relaxed), SourceFile { rel, kind }));
                    if batch.len() == BATCH {
                        found.push(Task::Files(std::mem::take(&mut batch)));
                    }
                }
            }
        }
        if !batch.is_empty() {
            found.push(Task::Files(batch));
        }
    }

    /// Check a given list of files (as `discover` returns it).
    pub fn run_files(&self, d: Discovery) -> Run {
        let Discovery { files, modules, has_version_catalog } = d;
        let threads = self.threads().min(files.len().max(1));
        let next = AtomicUsize::new(0);
        let mut findings = Vec::new();
        let mut stats = Stats::default();
        let mut fact_bufs = Vec::new();
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for _ in 0..threads {
                let handle = std::thread::Builder::new()
                    .stack_size(32 << 20)
                    .spawn_scoped(scope, || {
                        let mut w = Worker::new(self);
                        // Take files in small runs: fewer trips to the shared counter, and
                        // neighbouring files (one directory) stay on one thread.
                        const CHUNK: usize = 8;
                        loop {
                            let start = next.fetch_add(CHUNK, Ordering::Relaxed);
                            if start >= files.len() {
                                break;
                            }
                            for i in start..(start + CHUNK).min(files.len()) {
                                w.check(i as u32, &files[i]);
                            }
                        }
                        (w.findings, w.stats, w.sink.facts)
                    })
                    .expect("spawn worker");
                handles.push(handle);
            }
            for h in handles {
                let (f, s, facts) = h.join().expect("worker panicked");
                findings.extend(f);
                stats.add(&s, facts.facts.len());
                fact_bufs.push(facts);
            }
        });
        self.conclude(files, modules, has_version_catalog, findings, stats, fact_bufs)
    }

    /// Run the project checks, and put the findings in order.
    fn conclude(&self, files: Vec<SourceFile>, modules: Vec<String>, has_version_catalog: bool, mut findings: Vec<Finding>, stats: Stats, fact_bufs: Vec<FactBuf>) -> Run {
        if !self.project_checks.is_empty() {
            let project = Project::build(&files, &modules, has_version_catalog, self.cfg.min_sdk, fact_bufs);
            findings.extend(self.finish(project));
        }
        let metas = self.metas.clone();
        findings.sort_by(|a, b| {
            (a.file, a.line, a.col, metas[a.rule as usize].id, &a.msg).cmp(&(b.file, b.line, b.col, metas[b.rule as usize].id, &b.msg))
        });
        let severities = self.metas.iter().zip(&self.states).map(|(m, s)| s.severity.unwrap_or(m.severity)).collect();
        Run { files, findings, stats, metas, severities }
    }

    /// Run the project checks over the joined facts.
    fn finish(&self, mut project: Project) -> Vec<Finding> {
        let mut out = Vec::new();
        for &ci in &self.project_checks {
            let check = &self.registry.checks[ci as usize];
            project.owner = ci;
            let mut sink = ProjectSink { issues: check.issues(), base: self.issue_base[ci as usize], bytes: project.bytes(), findings: Vec::new() };
            check.finish(&project, &mut sink);
            for f in sink.findings {
                let st = &self.states[f.rule as usize];
                let rel = project.files[f.file as usize].rel.as_bytes();
                if st.active && file_on(st, rel) {
                    out.push(f);
                }
            }
        }
        out
    }
}

#[inline]
fn file_on(st: &RuleState, rel: &[u8]) -> bool {
    !st.excludes.iter().any(|g| glob_match(g.as_bytes(), rel)) && (st.includes.is_empty() || st.includes.iter().any(|g| glob_match(g.as_bytes(), rel)))
}

fn classify(rel: &str, name: &str) -> Option<FileKind> {
    if name.ends_with(".kt") {
        return Some(FileKind::Kotlin);
    }
    if name.ends_with(".gradle.kts") {
        return Some(FileKind::Gradle);
    }
    if name == "AndroidManifest.xml" {
        return Some(FileKind::Xml(XmlKind::Manifest));
    }
    // res/<type>[-qualifiers]/<file>
    let mut parts = rel.rsplit('/');
    parts.next();
    let dir = parts.next()?;
    let res = parts.next()?;
    if res != "res" {
        return None;
    }
    if !name.ends_with(".xml") {
        // An image, a font, a raw file: a resource by its name alone.
        return if name.starts_with('.') { None } else { Some(FileKind::Asset) };
    }
    Some(FileKind::Xml(android::xml_kind_of(android::split_folder(dir).0)))
}

struct Worker<'e> {
    engine: &'e Engine,
    buf: Vec<u8>,
    path: String,
    kt: KtWorkspace,
    xml: XmlDoc,
    sink: Sink,
    /// Which rules are on for the current file (per-rule `excludes` / `includes`).
    on: Vec<bool>,
    /// Which path scopes the current file is in.
    scope_on: Vec<bool>,
    /// Which lint checks run on the current file.
    check_on: Vec<bool>,
    ignore: Vec<u8>,
    findings: Vec<Finding>,
    stats: Stats,
}

impl<'e> Worker<'e> {
    fn new(engine: &'e Engine) -> Worker<'e> {
        Worker {
            engine,
            buf: Vec::with_capacity(1 << 16),
            path: String::new(),
            kt: KtWorkspace::default(),
            xml: XmlDoc::default(),
            sink: Sink::new(),
            on: vec![false; engine.metas.len()],
            scope_on: vec![false; engine.scopes.len()],
            check_on: vec![false; engine.registry.checks.len()],
            ignore: Vec::new(),
            findings: Vec::new(),
            stats: Stats::default(),
        }
    }

    fn check(&mut self, id: u32, file: &SourceFile) {
        match self.engine.slow_ms {
            None => self.check_file(id, file),
            Some(limit) => {
                let t = std::time::Instant::now();
                self.check_file(id, file);
                let ms = t.elapsed().as_millis();
                if ms >= limit {
                    eprintln!("lintel: {ms} ms {} ({} bytes)", file.rel, self.buf.len());
                }
            }
        }
    }

    fn check_file(&mut self, id: u32, file: &SourceFile) {
        let e = self.engine;
        let collect = !e.project_checks.is_empty();
        if file.kind == FileKind::Asset {
            if collect {
                let mut parts = file.rel.rsplit('/');
                let name = parts.next().unwrap_or("");
                let (ty, config) = android::split_folder(parts.next().unwrap_or(""));
                let stem = name.split('.').next().unwrap_or(name);
                let first = self.sink.facts.facts.len();
                self.sink.fact_as(crate::rules::CORE, crate::project::core::RES_DEF, u32::MAX, 0, ty.as_bytes(), stem.as_bytes(), config.as_bytes(), crate::project::res_flags::FILE);
                for f in &mut self.sink.facts.facts[first..] {
                    f.file = id;
                    f.line = 1;
                    f.col = 1;
                }
            }
            return;
        }
        self.path.clear();
        self.path.push_str(&e.cfg.root.to_string_lossy());
        self.path.push('/');
        self.path.push_str(&file.rel);
        if !read_file(&self.path, &mut self.buf) {
            return;
        }
        self.stats.bytes += self.buf.len() as u64;
        let rel = file.rel.as_bytes();
        for (i, (ex, inc)) in e.scopes.iter().enumerate() {
            self.scope_on[i] = !ex.iter().any(|g| glob_match(g.as_bytes(), rel)) && (inc.is_empty() || inc.iter().any(|g| glob_match(g.as_bytes(), rel)));
        }
        for (i, st) in e.states.iter().enumerate() {
            self.on[i] = st.active && self.scope_on[e.rule_scope[i] as usize];
        }
        for (ci, check) in e.registry.checks.iter().enumerate() {
            // A project check sees every file: what it reports is decided when it reports.
            self.check_on[ci] = e.check_active[ci] && {
                let base = e.issue_base[ci] as usize;
                check.wants_project() || self.on[base..base + check.issues().len()].iter().any(|&b| b)
            };
        }
        self.sink.raw.clear();
        let first_fact = self.sink.facts.facts.len();
        let kt_count = e.registry.kt.len();
        match file.kind {
            FileKind::Kotlin | FileKind::Gradle => {
                self.kt.parse(&self.buf);
                self.stats.lines += self.kt.lexed.line_count() as u64;
                if self.kt.syntax_errors > 0 && file.kind == FileKind::Kotlin {
                    self.stats.syntax_errors += self.kt.syntax_errors;
                    self.stats.files_with_syntax_errors += 1;
                }
                let kf = KtFile { path: &file.rel, src: &self.buf, lexed: &self.kt.lexed, tree: &self.kt.tree, root: &e.root_str, script: self.kt.script };
                let kinds = &self.kt.tree.kind;
                if file.kind == FileKind::Kotlin {
                    self.stats.kotlin_files += 1;
                    for &r in &e.kt_active {
                        if self.on[r as usize] {
                            self.sink.rule = r;
                            e.registry.kt[r as usize].file(&kf, &mut self.sink);
                        }
                    }
                    for &ci in &e.kt_file_checks {
                        if self.check_on[ci as usize] {
                            enter(&mut self.sink, e, ci);
                            e.registry.checks[ci as usize].kt_file(&kf, &mut self.sink);
                        }
                    }
                    if collect {
                        android::collect_kt(&kf, &mut self.sink);
                    }
                    for n in 0..kinds.len() {
                        let wanted = &e.dispatch[kinds[n] as usize];
                        if wanted.is_empty() {
                            continue;
                        }
                        for &slot in wanted {
                            let slot = slot as usize;
                            if slot < kt_count {
                                if self.on[slot] {
                                    self.sink.rule = slot as u16;
                                    e.registry.kt[slot].node(&kf, n as u32, &mut self.sink);
                                }
                            } else if self.check_on[slot - kt_count] {
                                let ci = (slot - kt_count) as u16;
                                enter(&mut self.sink, e, ci);
                                e.registry.checks[ci as usize].node(&kf, n as u32, &mut self.sink);
                            }
                        }
                    }
                } else {
                    self.stats.gradle_files += 1;
                    if e.any_gradle {
                        for n in 0..kinds.len() {
                            for &ci in &e.gradle_dispatch[kinds[n] as usize] {
                                if self.check_on[ci as usize] {
                                    enter(&mut self.sink, e, ci);
                                    e.registry.checks[ci as usize].gradle_node(&kf, n as u32, &mut self.sink);
                                }
                            }
                        }
                    }
                }
                let has_raw = !self.sink.raw.is_empty();
                let has_facts = self.sink.facts.facts.len() > first_fact;
                if has_raw || has_facts {
                    let suppressions = may_suppress(&self.buf);
                    for raw in self.sink.raw.drain(..) {
                        if !self.on[raw.rule as usize] {
                            continue;
                        }
                        let meta = e.metas[raw.rule as usize];
                        let st = &e.states[raw.rule as usize];
                        if raw.node != u32::MAX
                            && (suppressions || !st.ignore_annotated.is_empty() || !st.ignore_function.is_empty())
                            && kt_suppressed(&kf, raw.node, meta, st, suppressions)
                        {
                            continue;
                        }
                        let (line, col) = self.kt.lexed.line_col(&self.buf, raw.off);
                        let anchor = anchor_hash(&self.buf, &self.kt.lexed.line_starts, line);
                        self.findings.push(Finding { rule: raw.rule, file: id, line, col, msg: raw.msg, anchor });
                    }
                    for i in first_fact..self.sink.facts.facts.len() {
                        let (off, node) = {
                            let f = &self.sink.facts.facts[i];
                            (f.off, f.node)
                        };
                        let (line, col) = self.kt.lexed.line_col(&self.buf, off);
                        let anchor = anchor_hash(&self.buf, &self.kt.lexed.line_starts, line);
                        let mut ignore = Str::default();
                        if suppressions && node != u32::MAX {
                            self.ignore.clear();
                            kt_suppress_ids(&kf, node, &mut self.ignore);
                            if !self.ignore.is_empty() {
                                ignore = self.sink.facts.put(&self.ignore);
                            }
                        }
                        let f = &mut self.sink.facts.facts[i];
                        f.file = id;
                        f.line = line;
                        f.col = col;
                        f.anchor = anchor;
                        f.ignore = ignore;
                    }
                }
            }
            FileKind::Xml(kind) => {
                self.stats.xml_files += 1;
                self.xml.parse(&self.buf);
                self.stats.lines += self.xml.line_starts.len() as u64;
                let xf = XmlFile { path: &file.rel, src: &self.buf, doc: &self.xml, kind };
                let bit = 1u32 << kind as u32;
                for ci in 0..self.check_on.len() {
                    self.check_on[ci] = self.check_on[ci] && e.xml_mask[ci] & bit != 0;
                }
                for &ci in &e.xml_file_checks {
                    if self.check_on[ci as usize] {
                        enter(&mut self.sink, e, ci);
                        e.registry.checks[ci as usize].xml_file(&xf, &mut self.sink);
                    }
                }
                if collect {
                    android::collect_xml(&xf, &mut self.sink);
                }
                let any_elem = !(e.elem_map.is_empty() && e.elem_all.is_empty());
                let any_attr = !(e.attr_map.is_empty() && e.attr_all.is_empty());
                if any_elem || any_attr {
                    for el in xf.elems() {
                        if any_elem {
                            for &ci in &e.elem_all {
                                if self.check_on[ci as usize] {
                                    enter(&mut self.sink, e, ci);
                                    e.registry.checks[ci as usize].element(&xf, el, &mut self.sink);
                                }
                            }
                            if let Some(list) = e.elem_map.get(&name_hash(xf.name(el))) {
                                for &ci in list {
                                    if self.check_on[ci as usize] {
                                        enter(&mut self.sink, e, ci);
                                        e.registry.checks[ci as usize].element(&xf, el, &mut self.sink);
                                    }
                                }
                            }
                        }
                        if any_attr {
                            for a in xf.attrs(el) {
                                for &ci in &e.attr_all {
                                    if self.check_on[ci as usize] {
                                        enter(&mut self.sink, e, ci);
                                        e.registry.checks[ci as usize].attribute(&xf, el, a, &mut self.sink);
                                    }
                                }
                                if let Some(list) = e.attr_map.get(&name_hash(xf.local(a))) {
                                    for &ci in list {
                                        if self.check_on[ci as usize] {
                                            enter(&mut self.sink, e, ci);
                                            e.registry.checks[ci as usize].attribute(&xf, el, a, &mut self.sink);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                for raw in self.sink.raw.drain(..) {
                    if !self.on[raw.rule as usize] {
                        continue;
                    }
                    let meta = e.metas[raw.rule as usize];
                    if raw.node != u32::MAX && xml_suppressed(&xf, raw.node, meta) {
                        continue;
                    }
                    let (line, col) = self.xml.line_col(&self.buf, raw.off);
                    let anchor = anchor_hash(&self.buf, &self.xml.line_starts, line);
                    self.findings.push(Finding { rule: raw.rule, file: id, line, col, msg: raw.msg, anchor });
                }
                for i in first_fact..self.sink.facts.facts.len() {
                    let (off, node) = {
                        let f = &self.sink.facts.facts[i];
                        (f.off, f.node)
                    };
                    let (line, col) = self.xml.line_col(&self.buf, off);
                    let anchor = anchor_hash(&self.buf, &self.xml.line_starts, line);
                    let mut ignore = Str::default();
                    if node != u32::MAX {
                        self.ignore.clear();
                        xml_ignore_ids(&xf, node, &mut self.ignore);
                        if !self.ignore.is_empty() {
                            ignore = self.sink.facts.put(&self.ignore);
                        }
                    }
                    let f = &mut self.sink.facts.facts[i];
                    f.file = id;
                    f.line = line;
                    f.col = col;
                    f.anchor = anchor;
                    f.ignore = ignore;
                }
            }
            FileKind::Asset => {}
        }
    }
}

/// Read a whole file into a reused buffer with as few system calls as the file allows: open,
/// one read for a file smaller than the buffer, close. (`read_to_end` asks for the size and the
/// position first and reads once more to see the end: twice the calls, and on a large project
/// the calls are most of the time.)
fn read_file(path: &str, buf: &mut Vec<u8>) -> bool {
    let Ok(mut f) = std::fs::File::open(path) else { return false };
    buf.clear();
    if buf.capacity() < (1 << 16) {
        buf.reserve(1 << 16);
    }
    loop {
        let len = buf.len();
        let cap = buf.capacity();
        // SAFETY: the bytes up to `cap` are allocated; `read` writes at most `cap - len` of them
        // and the length is set to exactly what it wrote.
        let spare = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr().add(len), cap - len) };
        match f.read(spare) {
            Ok(n) => {
                unsafe { buf.set_len(len + n) };
                // A regular file gives fewer bytes than asked only at its end.
                if n < cap - len {
                    return true;
                }
                buf.reserve(cap);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
}

/// Point the sink at a lint check: its issues, and its facts.
#[inline]
fn enter(sink: &mut Sink, e: &Engine, ci: u16) {
    sink.issues = e.registry.checks[ci as usize].issues();
    sink.base = e.issue_base[ci as usize];
    sink.owner = ci;
}

/// FNV-1a over a line's bytes, skipping whitespace.
fn anchor_hash(src: &[u8], line_starts: &[u32], line: u32) -> u32 {
    let start = line_starts[(line - 1) as usize] as usize;
    let end = line_starts.get(line as usize).map(|&e| e as usize).unwrap_or(src.len());
    let mut h: u32 = 0x811c9dc5;
    for &b in &src[start..end] {
        if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
            continue;
        }
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

/// Whether a Kotlin file mentions suppression at all; most don't, and then no finding needs its
/// ancestors searched for `@Suppress`.
fn may_suppress(src: &[u8]) -> bool {
    // "Suppress" covers @Suppress, @SuppressWarnings and @SuppressLint.
    let needle = b"Suppress";
    src.windows(needle.len()).any(|w| w == needle)
}

/// The annotation entries that apply at a node: those of each declaration or annotated expression
/// around it, and the file's. Calls `each` with every one; stops when it returns true.
fn annotations_around(f: &KtFile, node: u32, mut each: impl FnMut(u32, u32) -> bool) -> bool {
    let tree = f.tree;
    let mut n = node;
    loop {
        let k = tree.k(n);
        // Annotations sit in a declaration's modifier list, or wrap an expression.
        let annotated = match k {
            K::Annotated | K::File => Some(n),
            _ => tree.child(n, K::ModifierList),
        };
        if let Some(holder) = annotated {
            let range = if k == K::File {
                match tree.child(n, K::FileAnnotationList) {
                    Some(l) => tree.descendants(l),
                    None => 0..0,
                }
            } else if k == K::Annotated {
                // Only the annotations themselves, not the expression they are on.
                let first_non_annotation =
                    tree.children(n).find(|&c| !matches!(tree.k(c), K::AnnotationEntry | K::Annotation)).unwrap_or(tree.end[n as usize]);
                n + 1..first_non_annotation
            } else {
                tree.descendants(holder)
            };
            for a in range {
                if tree.k(a) == K::AnnotationEntry && each(a, n) {
                    return true;
                }
            }
        }
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => return false,
        }
    }
}

fn is_suppress_annotation(name: &[u8]) -> bool {
    name == b"Suppress" || name == b"SuppressWarnings" || name == b"SuppressLint"
}

/// Whether an annotation or a configured `ignoreAnnotated` / `ignoreFunction` silences a finding
/// about `node`.
fn kt_suppressed(f: &KtFile, node: u32, meta: &RuleMeta, st: &RuleState, suppressions: bool) -> bool {
    let tree = f.tree;
    if annotations_around(f, node, |a, _| {
        let name = f.annotation_name(a);
        if suppressions && is_suppress_annotation(name) {
            if let Some(args) = tree.child(a, K::ValueArgumentList) {
                for s in tree.descendants(args) {
                    if tree.k(s) == K::LiteralStringEntry && suppresses(f.text(s), meta) {
                        return true;
                    }
                }
            }
        }
        !st.ignore_annotated.is_empty() && st.ignore_annotated.iter().any(|w| annotation_matches(w, name))
    }) {
        return true;
    }
    if !st.ignore_function.is_empty() {
        let mut n = Some(node);
        while let Some(x) = n {
            if tree.k(x) == K::Fun {
                if let Some(name) = f.name(x) {
                    if st.ignore_function.iter().any(|w| w.rsplit('.').next().unwrap_or(w).as_bytes() == name) {
                        return true;
                    }
                }
            }
            n = tree.parent_of(x);
        }
    }
    false
}

/// Every id named by a `@Suppress`-like annotation around a node, comma-separated.
fn kt_suppress_ids(f: &KtFile, node: u32, out: &mut Vec<u8>) {
    let tree = f.tree;
    annotations_around(f, node, |a, _| {
        if is_suppress_annotation(f.annotation_name(a)) {
            if let Some(args) = tree.child(a, K::ValueArgumentList) {
                for s in tree.descendants(args) {
                    if tree.k(s) == K::LiteralStringEntry {
                        if !out.is_empty() {
                            out.push(b',');
                        }
                        out.extend_from_slice(f.text(s));
                    }
                }
            }
        }
        false
    });
}

/// `ignoreAnnotated` names an annotation by its simple name or its qualified name.
fn annotation_matches(wanted: &str, name: &[u8]) -> bool {
    let simple = wanted.rsplit('.').next().unwrap_or(wanted);
    if simple.contains('*') {
        return glob_match(simple.as_bytes(), name);
    }
    simple.as_bytes() == name
}

/// Whether one string in a `@Suppress(...)` names this rule.
fn suppresses(arg: &[u8], meta: &RuleMeta) -> bool {
    let arg = std::str::from_utf8(arg).unwrap_or("");
    let bare = arg.strip_prefix("detekt:").or_else(|| arg.strip_prefix("detekt.")).unwrap_or(arg);
    if bare.eq_ignore_ascii_case("all") {
        return true;
    }
    match meta.origin {
        Origin::Detekt => bare == meta.id || bare == meta.set || meta.aliases.contains(&bare),
        Origin::Custom => bare == meta.id || bare == meta.set,
        Origin::Lint => arg == meta.id || arg.strip_prefix("AndroidLint") == Some(meta.id) || meta.aliases.contains(&arg),
    }
}

/// `tools:ignore="A,B"` on the element or one around it.
fn xml_suppressed(f: &XmlFile, elem: u32, meta: &RuleMeta) -> bool {
    let mut e = Some(elem);
    while let Some(el) = e {
        if (el as usize) >= f.doc.elems.len() {
            return false;
        }
        if let Some(v) = f.attr_str(el, b"tools:ignore") {
            for part in v.split(|&b| b == b',') {
                let part = std::str::from_utf8(part).unwrap_or("").trim();
                if part == meta.id || part.eq_ignore_ascii_case("all") {
                    return true;
                }
            }
        }
        e = f.parent(el);
    }
    false
}

/// Every id in a `tools:ignore` on an element or one around it, comma-separated.
fn xml_ignore_ids(f: &XmlFile, elem: u32, out: &mut Vec<u8>) {
    let mut e = Some(elem);
    while let Some(el) = e {
        if (el as usize) >= f.doc.elems.len() {
            return;
        }
        if let Some(v) = f.attr_str(el, b"tools:ignore") {
            for part in v.split(|&b| b == b',') {
                let part = std::str::from_utf8(part).unwrap_or("").trim();
                if !part.is_empty() {
                    if !out.is_empty() {
                        out.push(b',');
                    }
                    out.extend_from_slice(part.as_bytes());
                }
            }
        }
        e = f.parent(el);
    }
}
