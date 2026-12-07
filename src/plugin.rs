//! Plugins: rule crates built as shared libraries and loaded at run time, as detekt loads plugin
//! jars and lint loads a library's `lint.jar`. A plugin can be rebuilt and shipped without
//! rebuilding dittomark, and works with any dittomark that speaks the same interface version.
//!
//! The interface is deliberately small and owns no memory layout but its own: dittomark gives the
//! plugin a file (its path and bytes), the plugin parses it with its own copy of dittomark's parser,
//! runs its rules, and calls back with each finding (rule, byte offset, message). Nothing about
//! dittomark's tree crosses the boundary, so a plugin built against one dittomark keeps working with the
//! next. The cost is one more parse of each Kotlin file, a few milliseconds on a large project.
//!
//! Version 1 has one optional extension (`dittomark_plugin_v1_ext`, `PluginExtV1`), which a host
//! that does not know it never asks for: XML files, and the rules of `crate::api`, whose type
//! queries the plugin asks the host (`QueryFn`), naming a node by its byte range.
//!
//! Writing one: a crate with `crate-type = ["cdylib"]`, depending on `dittomark`, whose rules are
//! ordinary `KtRule`s, and one line: `dittomark::export_plugin!("my-rules", "1.0.0", |registry| { registry.kt.push(…) });`.
//! Loading one: `plugins = ["path/to/libmy_rules.dylib"]` (`.so` on Linux, `my_rules.dll` on
//! Windows) in `dittomark.toml`, or `--plugin PATH`.

use crate::api::{Method, MethodKind, Resolver, SemResolver};
use crate::kotlin::{KtFile, KtWorkspace, K};
use crate::rules::lint::types::Typed;
use crate::rules::{LintCheck, Origin, Registry, RuleMeta, Severity, Sink, XmlKind, ALL_XML};
use crate::xml::{XmlDoc, XmlFile};
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::Path;

/// The interface version. A plugin exporting another version is refused, not guessed at.
pub const ABI: u32 = 1;

/// What a plugin exports, under the symbol `dittomark_plugin_v1`.
#[repr(C)]
pub struct PluginV1 {
    pub abi: u32,
    pub name: *const c_char,
    pub version: *const c_char,
    pub rule_count: u32,
    pub rules: *const RuleInfoV1,
    /// Read the rules' options from detekt-style YAML (the whole configuration file's text).
    pub configure: extern "C" fn(yaml: *const u8, len: usize),
    /// Check one Kotlin file. `enabled` has `rule_count` bytes, 1 for each rule to run. Findings
    /// come back through `report`, with `ctx` passed through unchanged.
    pub check: extern "C" fn(path: *const u8, path_len: usize, src: *const u8, src_len: usize, script: u8, enabled: *const u8, report: ReportFn, ctx: *mut c_void),
}

/// One finding: the rule (an index into the plugin's rules), where (a byte offset, or an explicit
/// 1-based line and column when `line` is not 0), and the message (UTF-8, not NUL-terminated).
pub type ReportFn = extern "C" fn(ctx: *mut c_void, rule: u32, offset: u32, line: u32, col: u32, msg: *const u8, msg_len: usize);

#[repr(C)]
pub struct RuleInfoV1 {
    pub id: *const c_char,
    pub set: *const c_char,
    /// 0 info, 1 warning, 2 error.
    pub severity: u8,
    pub default_active: u8,
}

/// The extension of version 1, under the symbol `dittomark_plugin_v1_ext`: optional. A plugin
/// without it is run as before; a host without it never looks for it.
#[repr(C)]
pub struct PluginExtV1 {
    /// `size_of::<PluginExtV1>()` as the plugin was built: fields added at the end later are read
    /// only from a plugin that has them.
    pub size: u32,
    /// The same as `PluginV1::rule_count`.
    pub rule_count: u32,
    /// One byte per rule: 0 a custom rule (configured as a detekt plugin's), 1 a lint issue
    /// (configured, suppressed and baselined as lint's).
    pub origins: *const u8,
    /// Whether `PluginV1::check` runs any rule. 0: the host need not call it.
    pub syntactic: u8,
    /// Whether `check_typed` runs any rule.
    pub typed: u8,
    /// Bit `1 << (XmlKind as u32)` for each kind of XML file `check_xml` reads.
    pub xml_kinds: u32,
    /// Check one Kotlin file in the second pass, with type queries answered through `query`
    /// (`qctx` passed through unchanged). The rest as `PluginV1::check`.
    pub check_typed: extern "C" fn(path: *const u8, path_len: usize, src: *const u8, src_len: usize, enabled: *const u8, report: ReportFn, ctx: *mut c_void, query: QueryFn, qctx: *mut c_void),
    /// Check one XML file of the kind `kind` (`XmlKind as u32`); `src` is UTF-8. The rest as
    /// `PluginV1::check`.
    pub check_xml: extern "C" fn(path: *const u8, path_len: usize, src: *const u8, src_len: usize, kind: u32, enabled: *const u8, report: ReportFn, ctx: *mut c_void),
}

/// A type query from a plugin: `op` (`Q_*`) about the node of the checked file at bytes
/// `start..end` (or about the name `arg`). Each answer comes back through `answer`, with `actx`;
/// the return is 0 when the host cannot tell, 1 when it answered, 2 when it answered and the
/// answers are all there are (supertypes).
pub type QueryFn = extern "C" fn(qctx: *mut c_void, op: u32, start: u32, end: u32, arg: *const u8, arg_len: usize, answer: AnswerFn, actx: *mut c_void) -> u32;
pub type AnswerFn = extern "C" fn(actx: *mut c_void, s: *const u8, len: usize);

/// The declarations a call can mean: one answer each, `kind\nowner\nname\nmember` (kind `f`
/// function, `c` constructor, `p` property; member `1` or `0`).
pub const Q_CALLEES: u32 = 1;
/// The qualified names of a class-like node's supertypes, itself first.
pub const Q_SUPERTYPES: u32 = 2;
/// The same for the class named `arg`.
pub const Q_SUPERTYPES_OF: u32 = 3;
/// The qualified name of an annotation entry's class.
pub const Q_ANNOTATION: u32 = 4;

// SAFETY: the pointers in these structs point at data the plugin leaks for the life of the
// process and never changes after building it.
unsafe impl Send for PluginV1 {}
unsafe impl Sync for PluginV1 {}
unsafe impl Send for RuleInfoV1 {}
unsafe impl Sync for RuleInfoV1 {}
unsafe impl Send for PluginExtV1 {}
unsafe impl Sync for PluginExtV1 {}

fn xml_kinds_of(mask: u32) -> Vec<XmlKind> {
    ALL_XML.iter().copied().filter(|&k| mask & (1u32 << k as u32) != 0).collect()
}

// ---------------------------------------------------------------------------------------------
// The host side: loading a plugin and running it as one more check.

/// The platform's dynamic loader: `dlopen`/`dlsym` on macOS and Linux, `LoadLibraryW` /
/// `GetProcAddress` from kernel32 on Windows. A library, once opened, is never closed.
#[cfg(unix)]
mod dl {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::path::Path;

    extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }

    const RTLD_NOW: c_int = 2;

    /// Open the library at `path`, or say why not (the loader's own message).
    pub fn open(path: &Path) -> Result<*mut c_void, String> {
        let c = CString::new(path.as_os_str().to_string_lossy().as_bytes()).map_err(|_| "bad path".to_string())?;
        // SAFETY: `c` is a valid NUL-terminated string; dlerror's message is read right after the
        // failing call, on the same thread.
        unsafe {
            let handle = dlopen(c.as_ptr(), RTLD_NOW);
            if handle.is_null() {
                return Err(super::cstr(dlerror()));
            }
            Ok(handle)
        }
    }

    /// The address of the exported symbol `name`, or null.
    pub fn sym(handle: *mut c_void, name: &CStr) -> *mut c_void {
        // SAFETY: `handle` came from `open` and is never closed; `name` is NUL-terminated.
        unsafe { dlsym(handle, name.as_ptr()) }
    }
}

#[cfg(windows)]
mod dl {
    use std::ffi::{c_char, c_void, CStr};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn GetLastError() -> u32;
    }

    /// Open the DLL at `path`, or say why not (the system's message for the error code).
    pub fn open(path: &Path) -> Result<*mut c_void, String> {
        // LoadLibraryW wants backslashes in a path, and a configuration file may well use `/`.
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().map(|c| if c == u16::from(b'/') { u16::from(b'\\') } else { c }).collect();
        if wide.contains(&0) {
            return Err("bad path".to_string());
        }
        wide.push(0);
        // SAFETY: `wide` is a valid NUL-terminated UTF-16 string; GetLastError is read right after
        // the failing call, on the same thread.
        unsafe {
            let handle = LoadLibraryW(wide.as_ptr());
            if handle.is_null() {
                // std formats the code with FormatMessageW, as dlerror's text is the loader's own:
                // "The specified module could not be found. (os error 126)".
                return Err(std::io::Error::from_raw_os_error(GetLastError() as i32).to_string());
            }
            Ok(handle)
        }
    }

    /// The address of the exported symbol `name`, or null.
    pub fn sym(handle: *mut c_void, name: &CStr) -> *mut c_void {
        // SAFETY: `handle` came from `open` and is never freed; `name` is NUL-terminated.
        unsafe { GetProcAddress(handle, name.as_ptr()) }
    }
}

/// A loaded plugin, as a check of dittomark's: its rules are its issues.
pub struct Plugin {
    api: &'static PluginV1,
    ext: Option<&'static PluginExtV1>,
    metas: &'static [&'static RuleMeta],
    xml_kinds: &'static [XmlKind],
    pub name: String,
    pub version: String,
}

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: the plugin's strings are NUL-terminated and live as long as the process.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// The fields of `PluginExtV1` a plugin must have for this host to read it.
const EXT_MIN_SIZE: usize = std::mem::size_of::<PluginExtV1>();

/// Load a plugin. The library stays loaded for the life of the process.
pub fn load(path: &Path) -> Result<Plugin, String> {
    #[cfg(not(any(unix, windows)))]
    {
        return Err(format!("{}: plugins are supported on macOS, Linux and Windows", path.display()));
    }
    #[cfg(any(unix, windows))]
    {
        let handle = dl::open(path).map_err(|e| format!("{}: {}", path.display(), e))?;
        // SAFETY: the symbol's type is the one the interface defines, and its version is checked
        // before anything else is read.
        unsafe {
            let sym = dl::sym(handle, c"dittomark_plugin_v1");
            if sym.is_null() {
                return Err(format!("{}: not a dittomark plugin (no `dittomark_plugin_v1`)", path.display()));
            }
            let entry: extern "C" fn() -> *const PluginV1 = std::mem::transmute(sym);
            let api = &*entry();
            if api.abi != ABI {
                return Err(format!("{}: plugin interface version {} (this dittomark speaks {})", path.display(), api.abi, ABI));
            }
            let ext_sym = dl::sym(handle, c"dittomark_plugin_v1_ext");
            let ext: Option<&'static PluginExtV1> = if ext_sym.is_null() {
                None
            } else {
                let ext_entry: extern "C" fn() -> *const PluginExtV1 = std::mem::transmute(ext_sym);
                let e = &*ext_entry();
                (e.size as usize >= EXT_MIN_SIZE && e.rule_count == api.rule_count).then_some(e)
            };
            let origins: &[u8] = match ext {
                Some(e) if !e.origins.is_null() => std::slice::from_raw_parts(e.origins, e.rule_count as usize),
                _ => &[],
            };
            let infos = std::slice::from_raw_parts(api.rules, api.rule_count as usize);
            let name = cstr(api.name);
            let set_default: &'static str = Box::leak(name.clone().into_boxed_str());
            let metas: Vec<&'static RuleMeta> = infos
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let set = cstr(r.set);
                    &*Box::leak(Box::new(RuleMeta {
                        id: Box::leak(cstr(r.id).into_boxed_str()),
                        origin: if origins.get(i) == Some(&1) { Origin::Lint } else { Origin::Custom },
                        set: if set.is_empty() { set_default } else { Box::leak(set.into_boxed_str()) },
                        default_active: r.default_active != 0,
                        severity: match r.severity {
                            0 => Severity::Info,
                            1 => Severity::Warning,
                            _ => Severity::Error,
                        },
                        default_excludes: &[],
                        aliases: &[],
                    }))
                })
                .collect();
            let xml_kinds: &'static [XmlKind] = Box::leak(xml_kinds_of(ext.map_or(0, |e| e.xml_kinds)).into_boxed_slice());
            Ok(Plugin { api, ext, metas: Box::leak(metas.into_boxed_slice()), xml_kinds, version: cstr(api.version), name })
        }
    }
}

struct Collected {
    found: Vec<(u32, u32, u32, u32, String)>,
}

extern "C" fn collect(ctx: *mut c_void, rule: u32, offset: u32, line: u32, col: u32, msg: *const u8, len: usize) {
    // SAFETY: `ctx` is the `Collected` passed to `check` below, alive for the call; `msg` points
    // at `len` bytes for the duration of this callback.
    let c = unsafe { &mut *(ctx as *mut Collected) };
    let text = unsafe { std::slice::from_raw_parts(msg, len) };
    c.found.push((rule, offset, line, col, String::from_utf8_lossy(text).into_owned()));
}

impl Plugin {
    /// Hand the configuration to the plugin (detekt-style YAML text).
    pub fn configure(&self, yaml: &str) {
        (self.api.configure)(yaml.as_ptr(), yaml.len());
    }

    fn enabled(&self, out: &Sink) -> Option<Vec<u8>> {
        let enabled: Vec<u8> = self.metas.iter().map(|m| out.is_enabled(m) as u8).collect();
        enabled.iter().any(|&e| e != 0).then_some(enabled)
    }

    /// Report what the plugin found, each about the node (or element) `node_at` says.
    fn report(&self, c: Collected, len: usize, node_at: impl Fn(u32) -> u32, out: &mut Sink) {
        for (rule, off, line, col, msg) in c.found {
            let Some(&meta) = self.metas.get(rule as usize) else { continue };
            let off = off.min(len as u32);
            let node = node_at(off);
            if line == 0 {
                out.report(meta, node, off, msg);
            } else {
                out.report_line_col(meta, node, line, col, msg);
            }
        }
    }
}

/// The node a finding at `off` is about, for `@Suppress`: the innermost node that holds it.
fn node_at(f: &KtFile, off: u32) -> u32 {
    let mut best = 0u32;
    let mut n = 0u32;
    let len = f.tree.len();
    while n < len {
        let (s, e) = f.span(n);
        if s <= off && off < e.max(s + 1) {
            best = n;
            n += 1; // descend
        } else {
            n = f.tree.end[n as usize]; // skip the subtree
        }
    }
    best
}

/// The element a finding at `off` is about, for `tools:ignore`: the innermost that holds it.
fn element_at(f: &XmlFile, off: u32) -> u32 {
    let mut best = u32::MAX;
    for e in f.elems() {
        let el = &f.doc.elems[e as usize];
        if el.start <= off && off < el.close_end.max(el.start + 1) {
            best = e;
        }
    }
    best
}

/// What `host_query` answers from: the file of the second pass and its resolver.
struct HostQuery<'x> {
    f: &'x KtFile<'x>,
    r: &'x mut dyn Resolver,
}

fn node_with_span(f: &KtFile, start: u32, end: u32, kinds: &[K]) -> Option<u32> {
    (0..f.tree.len()).find(|&n| kinds.contains(&f.tree.k(n)) && f.span(n) == (start, end))
}

extern "C" fn host_query(qctx: *mut c_void, op: u32, start: u32, end: u32, arg: *const u8, arg_len: usize, answer: AnswerFn, actx: *mut c_void) -> u32 {
    // SAFETY: `qctx` is the `HostQuery` `sem_file` passes, alive for the plugin's call; `arg`
    // points at `arg_len` bytes for the duration of this one.
    let q = unsafe { &mut *(qctx as *mut HostQuery) };
    let arg = unsafe { std::slice::from_raw_parts(arg, arg_len) };
    let arg = std::str::from_utf8(arg).unwrap_or("");
    let say = |s: &str| answer(actx, s.as_ptr(), s.len());
    let lists = |r: Option<(Vec<String>, bool)>| match r {
        Some((names, complete)) => {
            for n in &names {
                say(n);
            }
            if complete {
                2
            } else {
                1
            }
        }
        None => 0,
    };
    let f = q.f;
    match op {
        Q_CALLEES => {
            let Some(n) = node_with_span(f, start, end, &[K::Call]) else { return 0 };
            let Some(ms) = q.r.callees(n) else { return 0 };
            for m in ms {
                let kind = match m.kind {
                    MethodKind::Function => 'f',
                    MethodKind::Constructor => 'c',
                    MethodKind::Property => 'p',
                };
                say(&format!("{kind}\n{}\n{}\n{}", m.owner, m.name, m.member as u8));
            }
            1
        }
        Q_SUPERTYPES => {
            let Some(n) = node_with_span(f, start, end, &[K::Class, K::ObjectDeclaration, K::ObjectLiteral, K::EnumEntry]) else { return 0 };
            lists(q.r.supertypes(n))
        }
        Q_SUPERTYPES_OF => lists(q.r.supertypes_of(arg)),
        Q_ANNOTATION => {
            let Some(n) = node_with_span(f, start, end, &[K::AnnotationEntry]) else { return 0 };
            match q.r.annotation(n) {
                Some(a) => {
                    say(&a);
                    1
                }
                None => 0,
            }
        }
        _ => 0,
    }
}

impl LintCheck for Plugin {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        self.metas
    }

    fn wants_kt_file(&self) -> bool {
        self.ext.map_or(true, |e| e.syntactic != 0)
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let Some(enabled) = self.enabled(out) else { return };
        let mut c = Collected { found: Vec::new() };
        (self.api.check)(f.path.as_ptr(), f.path.len(), f.src.as_ptr(), f.src.len(), f.script as u8, enabled.as_ptr(), collect, &mut c as *mut Collected as *mut c_void);
        self.report(c, f.src.len(), |off| node_at(f, off), out);
    }

    fn wants_sem_file(&self) -> bool {
        self.ext.is_some_and(|e| e.typed != 0)
    }

    fn sem_needs_classpath(&self) -> bool {
        false
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        let Some(ext) = self.ext else { return };
        let Some(enabled) = self.enabled(out) else { return };
        let f = cx.f;
        let mut r = SemResolver { sem: &mut *cx.sem };
        let mut q = HostQuery { f, r: &mut r };
        let mut c = Collected { found: Vec::new() };
        (ext.check_typed)(
            f.path.as_ptr(),
            f.path.len(),
            f.src.as_ptr(),
            f.src.len(),
            enabled.as_ptr(),
            collect,
            &mut c as *mut Collected as *mut c_void,
            host_query,
            &mut q as *mut HostQuery as *mut c_void,
        );
        self.report(c, f.src.len(), |off| node_at(f, off), out);
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        self.xml_kinds
    }

    fn wants_xml_file(&self) -> bool {
        !self.xml_kinds.is_empty()
    }

    // The plugin decides itself what runs on a file its parser rejects, as the engine does.
    fn reads_raw_text(&self) -> bool {
        !self.xml_kinds.is_empty()
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(ext) = self.ext else { return };
        let Some(enabled) = self.enabled(out) else { return };
        let mut c = Collected { found: Vec::new() };
        (ext.check_xml)(f.path.as_ptr(), f.path.len(), f.src.as_ptr(), f.src.len(), f.kind as u32, enabled.as_ptr(), collect, &mut c as *mut Collected as *mut c_void);
        self.report(c, f.src.len(), |off| element_at(f, off), out);
    }
}

// ---------------------------------------------------------------------------------------------
// The plugin side: what `export_plugin!` builds.

/// The plugin's half, built once from its registration function.
pub struct Exported {
    registry: std::sync::RwLock<Registry>,
    infos: Vec<RuleInfoV1>,
    /// The index of each check's first issue among the rules.
    check_base: Vec<usize>,
    origins: Vec<u8>,
    api: PluginV1,
    ext: PluginExtV1,
}

thread_local! {
    static WORKSPACE: std::cell::RefCell<KtWorkspace> = std::cell::RefCell::new(KtWorkspace::default());
    static XML: std::cell::RefCell<XmlDoc> = std::cell::RefCell::new(XmlDoc::default());
}

type CheckTypedFn = extern "C" fn(*const u8, usize, *const u8, usize, *const u8, ReportFn, *mut c_void, QueryFn, *mut c_void);
type CheckXmlFn = extern "C" fn(*const u8, usize, *const u8, usize, u32, *const u8, ReportFn, *mut c_void);

/// Build the exported interface. Called by `export_plugin!`; not for direct use.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn __build(
    name: &str,
    version: &str,
    register: fn(&mut Registry),
    configure: extern "C" fn(*const u8, usize),
    check: extern "C" fn(*const u8, usize, *const u8, usize, u8, *const u8, ReportFn, *mut c_void),
    check_typed: CheckTypedFn,
    check_xml: CheckXmlFn,
) -> Exported {
    let mut registry = Registry { kt: Vec::new(), checks: Vec::new() };
    register(&mut registry);
    let leak = |s: &str| CString::new(s).unwrap_or_default().into_raw() as *const c_char;
    let info = |m: &RuleMeta| RuleInfoV1 {
        id: leak(m.id),
        set: leak(m.set),
        severity: match m.severity {
            Severity::Info => 0,
            Severity::Warning => 1,
            Severity::Error => 2,
        },
        default_active: m.default_active as u8,
    };
    let mut metas: Vec<&'static RuleMeta> = registry.kt.iter().map(|r| r.meta()).collect();
    let mut check_base = Vec::new();
    for c in &registry.checks {
        check_base.push(metas.len());
        metas.extend(c.issues().iter().copied());
    }
    let infos: Vec<RuleInfoV1> = metas.iter().map(|m| info(m)).collect();
    let origins: Vec<u8> = metas.iter().map(|m| (m.origin == Origin::Lint) as u8).collect();
    let syntactic = registry.kt.iter().any(|r| r.portable().is_none()) || registry.checks.iter().any(|c| !c.kinds().is_empty() || c.wants_kt_file());
    let typed = registry.kt.iter().any(|r| r.portable().is_some()) || registry.checks.iter().any(|c| c.portable().is_some());
    let xml_kinds = registry.checks.iter().flat_map(|c| c.xml_kinds().iter()).fold(0u32, |m, &k| m | 1u32 << k as u32);
    let api = PluginV1 { abi: ABI, name: leak(name), version: leak(version), rule_count: infos.len() as u32, rules: std::ptr::null(), configure, check };
    let ext = PluginExtV1 {
        size: std::mem::size_of::<PluginExtV1>() as u32,
        rule_count: infos.len() as u32,
        origins: std::ptr::null(),
        syntactic: syntactic as u8,
        typed: typed as u8,
        xml_kinds,
        check_typed,
        check_xml,
    };
    let mut e = Exported { registry: std::sync::RwLock::new(registry), infos, check_base, origins, api, ext };
    e.api.rules = e.infos.as_ptr();
    e.ext.origins = e.origins.as_ptr();
    e
}

/// Type queries asked of the host across the interface, by the byte range of the node.
struct PluginResolver<'x> {
    f: &'x KtFile<'x>,
    query: QueryFn,
    qctx: *mut c_void,
}

extern "C" fn gather(actx: *mut c_void, s: *const u8, len: usize) {
    // SAFETY: `actx` is the `Vec<String>` `ask` passes, alive for the call; `s` points at `len`
    // bytes for the duration of this callback.
    let v = unsafe { &mut *(actx as *mut Vec<String>) };
    let text = unsafe { std::slice::from_raw_parts(s, len) };
    v.push(String::from_utf8_lossy(text).into_owned());
}

impl PluginResolver<'_> {
    fn ask(&self, op: u32, node: Option<u32>, arg: &str) -> (u32, Vec<String>) {
        let (start, end) = node.map_or((0, 0), |n| self.f.span(n));
        let mut answers: Vec<String> = Vec::new();
        let status = (self.query)(self.qctx, op, start, end, arg.as_ptr(), arg.len(), gather, &mut answers as *mut Vec<String> as *mut c_void);
        (status, answers)
    }

    fn list(&self, op: u32, node: Option<u32>, arg: &str) -> Option<(Vec<String>, bool)> {
        match self.ask(op, node, arg) {
            (0, _) => None,
            (s, names) => Some((names, s == 2)),
        }
    }
}

impl Resolver for PluginResolver<'_> {
    fn callees(&mut self, call: u32) -> Option<Vec<Method>> {
        let (status, answers) = self.ask(Q_CALLEES, Some(call), "");
        if status == 0 {
            return None;
        }
        answers
            .iter()
            .map(|a| {
                let mut parts = a.split('\n');
                let kind = match parts.next()? {
                    "f" => MethodKind::Function,
                    "c" => MethodKind::Constructor,
                    "p" => MethodKind::Property,
                    _ => return None,
                };
                let owner = parts.next()?.to_string();
                let name = parts.next()?.to_string();
                let member = parts.next()? == "1";
                Some(Method { name, owner, member, kind })
            })
            .collect()
    }

    fn supertypes(&mut self, class: u32) -> Option<(Vec<String>, bool)> {
        self.list(Q_SUPERTYPES, Some(class), "")
    }

    fn supertypes_of(&mut self, fq: &str) -> Option<(Vec<String>, bool)> {
        self.list(Q_SUPERTYPES_OF, None, fq)
    }

    fn annotation(&mut self, entry: u32) -> Option<String> {
        match self.ask(Q_ANNOTATION, Some(entry), "") {
            (0, _) => None,
            (_, mut a) => a.pop(),
        }
    }
}

impl Exported {
    pub fn api(&'static self) -> *const PluginV1 {
        &self.api
    }

    pub fn ext(&'static self) -> *const PluginExtV1 {
        &self.ext
    }

    /// `PluginV1::configure`: give each rule its options from the YAML.
    #[doc(hidden)]
    pub fn __configure(&self, yaml: &str) {
        let doc = crate::yaml::parse(yaml);
        let mut registry = self.registry.write().unwrap_or_else(|e| e.into_inner());
        for r in registry.kt.iter_mut() {
            let m = r.meta();
            let node = doc.get(m.set).and_then(|s| s.get(m.id));
            let cfg = crate::config::RuleConfig::for_node(node);
            r.configure(&cfg);
        }
        for c in registry.checks.iter_mut() {
            c.configure(&crate::config::RuleConfig::empty());
        }
    }

    /// Set the sink up for check `ci`; whether any of its issues is on.
    fn enter(&self, reg: &Registry, ci: usize, enabled: &[u8], sink: &mut Sink) -> bool {
        let c = &reg.checks[ci];
        let base = self.check_base[ci];
        sink.issues = c.issues();
        sink.base = base as u16;
        sink.owner = ci as u16;
        (base..base + c.issues().len()).any(|i| enabled.get(i).copied().unwrap_or(0) != 0)
    }

    fn sink(enabled: &[u8]) -> Sink {
        let mut sink = Sink::new();
        sink.enabled = enabled.iter().map(|&e| e != 0).collect();
        sink
    }

    fn send(sink: &mut Sink, report: ReportFn, ctx: *mut c_void) {
        for raw in sink.raw.drain(..) {
            let (line, col) = if raw.line == crate::rules::FILE_LEVEL { (0, 0) } else { (raw.line, raw.col) };
            report(ctx, raw.rule as u32, raw.off, line, col, raw.msg.as_ptr(), raw.msg.len());
        }
    }

    /// `PluginV1::check`: parse the file and run the plugin's rules over it (those that need no
    /// type queries).
    #[doc(hidden)]
    pub fn __check(&self, path: &str, src: &[u8], script: bool, enabled: &[u8], report: ReportFn, ctx: *mut c_void) {
        let reg = self.registry.read().unwrap_or_else(|e| e.into_inner());
        WORKSPACE.with(|ws| {
            let mut ws = ws.borrow_mut();
            if script {
                ws.parse_script(src);
            } else {
                ws.parse(src);
            }
            let mut f = KtFile::new(path, src, &ws.lexed, &ws.tree);
            f.script = script;
            let mut sink = Self::sink(enabled);
            for (i, r) in reg.kt.iter().enumerate() {
                if enabled.get(i).copied().unwrap_or(0) == 0 || r.portable().is_some() {
                    continue;
                }
                sink.rule = i as u16;
                r.file(&f, &mut sink);
                let kinds: &[K] = r.kinds();
                if !kinds.is_empty() {
                    for n in 0..f.tree.len() {
                        if kinds.contains(&f.tree.k(n)) {
                            r.node(&f, n, &mut sink);
                        }
                    }
                }
            }
            for (ci, c) in reg.checks.iter().enumerate() {
                if !self.enter(&reg, ci, enabled, &mut sink) {
                    continue;
                }
                if c.wants_kt_file() {
                    c.kt_file(&f, &mut sink);
                }
                let kinds = c.kinds();
                if !kinds.is_empty() {
                    for n in 0..f.tree.len() {
                        if kinds.contains(&f.tree.k(n)) {
                            c.node(&f, n, &mut sink);
                        }
                    }
                }
            }
            Self::send(&mut sink, report, ctx);
        });
    }

    /// `PluginExtV1::check_typed`: the rules of `crate::api`, asking the host their type queries.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn __check_typed(&self, path: &str, src: &[u8], enabled: &[u8], report: ReportFn, ctx: *mut c_void, query: QueryFn, qctx: *mut c_void) {
        let reg = self.registry.read().unwrap_or_else(|e| e.into_inner());
        WORKSPACE.with(|ws| {
            let mut ws = ws.borrow_mut();
            ws.parse(src);
            let f = KtFile::new(path, src, &ws.lexed, &ws.tree);
            let mut r = PluginResolver { f: &f, query, qctx };
            let mut sink = Self::sink(enabled);
            let run = |p: &dyn crate::api::Portable, r: &mut PluginResolver, sink: &mut Sink| {
                let kinds = p.portable_kinds();
                for n in 0..f.tree.len() {
                    if kinds.contains(&f.tree.k(n)) {
                        p.run(&f, n, r, sink);
                    }
                }
            };
            for (i, rule) in reg.kt.iter().enumerate() {
                let Some(p) = rule.portable() else { continue };
                if enabled.get(i).copied().unwrap_or(0) != 0 {
                    sink.rule = i as u16;
                    run(p, &mut r, &mut sink);
                }
            }
            for (ci, c) in reg.checks.iter().enumerate() {
                let Some(p) = c.portable() else { continue };
                if self.enter(&reg, ci, enabled, &mut sink) {
                    run(p, &mut r, &mut sink);
                }
            }
            Self::send(&mut sink, report, ctx);
        });
    }

    /// `PluginExtV1::check_xml`: parse the file and run the checks' XML hooks, as the engine
    /// does: elements by local name, attributes by local name, whole-file hooks first; on a file
    /// the parser rejects only the checks that read the raw text.
    #[doc(hidden)]
    pub fn __check_xml(&self, path: &str, src: &[u8], kind: u32, enabled: &[u8], report: ReportFn, ctx: *mut c_void) {
        let Some(kind) = ALL_XML.iter().copied().find(|&k| k as u32 == kind) else { return };
        let reg = self.registry.read().unwrap_or_else(|e| e.into_inner());
        XML.with(|doc| {
            let mut doc = doc.borrow_mut();
            doc.parse(src);
            let xf = XmlFile { path, src, doc: &*doc, kind };
            let malformed = doc.errors > 0;
            let mut sink = Self::sink(enabled);
            for (ci, c) in reg.checks.iter().enumerate() {
                if !c.xml_kinds().contains(&kind) || !self.enter(&reg, ci, enabled, &mut sink) {
                    continue;
                }
                if c.wants_xml_file() && (!malformed || c.reads_raw_text()) {
                    c.xml_file(&xf, &mut sink);
                }
                if malformed {
                    continue;
                }
                let (elements, attributes) = (c.elements(), c.attributes());
                if elements.is_empty() && attributes.is_empty() {
                    continue;
                }
                for el in xf.elems() {
                    let tag = xf.name(el);
                    let local = tag.iter().position(|&b| b == b':').map_or(tag, |i| &tag[i + 1..]);
                    if elements.iter().any(|&n| n == "*" || n.as_bytes() == local) {
                        c.element(&xf, el, &mut sink);
                    }
                    if !attributes.is_empty() {
                        for a in xf.attrs(el) {
                            let name = xf.local(a);
                            if attributes.iter().any(|&n| n == "*" || n.as_bytes() == name) {
                                c.attribute(&xf, el, a, &mut sink);
                            }
                        }
                    }
                }
            }
            Self::send(&mut sink, report, ctx);
        });
    }
}

/// Export this crate's rules as a dittomark plugin. In a `cdylib` crate:
///
/// ```
/// use dittomark::api::detekt::{rule, Rule, RuleInfo};
///
/// static INFO: RuleInfo = RuleInfo::new("my-rules", "MyRule", "What MyRule finds.");
///
/// #[derive(Default)]
/// struct MyRule;
///
/// impl Rule for MyRule {
///     fn info(&self) -> &'static RuleInfo { &INFO }
/// }
///
/// dittomark::export_plugin!("my-rules", "1.0.0", |registry| {
///     registry.kt.push(rule(MyRule));
/// });
///
/// # fn main() {
/// // What a dittomark that loads the library (`--plugin`, `plugins = […]`) is given.
/// let plugin = unsafe { &*dittomark_plugin_v1() };
/// assert_eq!(plugin.abi, dittomark::plugin::ABI);
/// assert_eq!(unsafe { std::ffi::CStr::from_ptr(plugin.name) }.to_str(), Ok("my-rules"));
/// assert_eq!(unsafe { std::ffi::CStr::from_ptr(plugin.version) }.to_str(), Ok("1.0.0"));
/// assert_eq!(plugin.rule_count, 1);
/// let first = unsafe { &*plugin.rules };
/// assert_eq!(unsafe { std::ffi::CStr::from_ptr(first.id) }.to_str(), Ok("MyRule"));
/// # }
/// ```
#[macro_export]
macro_rules! export_plugin {
    ($name:expr, $version:expr, $register:expr) => {
        static __DITTOMARK_PLUGIN: std::sync::OnceLock<$crate::plugin::Exported> = std::sync::OnceLock::new();

        fn __dittomark_get() -> &'static $crate::plugin::Exported {
            __DITTOMARK_PLUGIN.get_or_init(|| {
                let register: fn(&mut $crate::rules::Registry) = $register;
                $crate::plugin::__build($name, $version, register, __dittomark_configure, __dittomark_check, __dittomark_check_typed, __dittomark_check_xml)
            })
        }

        extern "C" fn __dittomark_configure(yaml: *const u8, len: usize) {
            // SAFETY: the host passes `len` readable bytes.
            let text = unsafe { std::slice::from_raw_parts(yaml, len) };
            let text = std::str::from_utf8(text).unwrap_or("");
            __dittomark_get().__configure(text);
        }

        extern "C" fn __dittomark_check(path: *const u8, path_len: usize, src: *const u8, src_len: usize, script: u8, enabled: *const u8, report: $crate::plugin::ReportFn, ctx: *mut std::ffi::c_void) {
            let e = __dittomark_get();
            // SAFETY: the host passes valid pointers and lengths for the duration of the call.
            let (path, src, enabled) = unsafe {
                (
                    std::str::from_utf8(std::slice::from_raw_parts(path, path_len)).unwrap_or(""),
                    std::slice::from_raw_parts(src, src_len),
                    std::slice::from_raw_parts(enabled, e.rule_count()),
                )
            };
            e.__check(path, src, script != 0, enabled, report, ctx);
        }

        extern "C" fn __dittomark_check_typed(
            path: *const u8,
            path_len: usize,
            src: *const u8,
            src_len: usize,
            enabled: *const u8,
            report: $crate::plugin::ReportFn,
            ctx: *mut std::ffi::c_void,
            query: $crate::plugin::QueryFn,
            qctx: *mut std::ffi::c_void,
        ) {
            let e = __dittomark_get();
            // SAFETY: the host passes valid pointers and lengths for the duration of the call.
            let (path, src, enabled) = unsafe {
                (
                    std::str::from_utf8(std::slice::from_raw_parts(path, path_len)).unwrap_or(""),
                    std::slice::from_raw_parts(src, src_len),
                    std::slice::from_raw_parts(enabled, e.rule_count()),
                )
            };
            e.__check_typed(path, src, enabled, report, ctx, query, qctx);
        }

        extern "C" fn __dittomark_check_xml(path: *const u8, path_len: usize, src: *const u8, src_len: usize, kind: u32, enabled: *const u8, report: $crate::plugin::ReportFn, ctx: *mut std::ffi::c_void) {
            let e = __dittomark_get();
            // SAFETY: the host passes valid pointers and lengths for the duration of the call.
            let (path, src, enabled) = unsafe {
                (
                    std::str::from_utf8(std::slice::from_raw_parts(path, path_len)).unwrap_or(""),
                    std::slice::from_raw_parts(src, src_len),
                    std::slice::from_raw_parts(enabled, e.rule_count()),
                )
            };
            e.__check_xml(path, src, kind, enabled, report, ctx);
        }

        #[no_mangle]
        pub extern "C" fn dittomark_plugin_v1() -> *const $crate::plugin::PluginV1 {
            __dittomark_get().api()
        }

        #[no_mangle]
        pub extern "C" fn dittomark_plugin_v1_ext() -> *const $crate::plugin::PluginExtV1 {
            __dittomark_get().ext()
        }
    };
}

impl Exported {
    #[doc(hidden)]
    pub fn rule_count(&self) -> usize {
        self.infos.len()
    }
}
