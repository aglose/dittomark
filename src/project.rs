//! The project as a whole: what checks that need more than one file read.
//!
//! Nothing is read twice for this. While each thread checks its files it also notes facts (a
//! resource defined here, a resource used there, a class declared, whatever a check asks to
//! remember), each a few integers and byte ranges. When every file has been seen the threads'
//! facts are joined and sorted, and each project check reads the ones it needs. The cost is the
//! size of the facts, not of the project.

use crate::engine::{Finding, SourceFile};
use crate::rules::{Fact, FactBuf, IdHash, RuleMeta, Str, CORE};
use std::collections::HashSet;

/// Tags of the shared facts (owner `CORE`).
pub mod core {
    /// A resource is defined: `a` its type (`string`), `b` its name, `c` the configuration of the
    /// folder it is in (`es`, `night`, empty for the default); `n` is `ResFlags`.
    pub const RES_DEF: u16 = 1;
    /// A resource is used: `a` its type, `b` its name. `n` is 1 for a framework resource
    /// (`@android:…`), else 0.
    pub const RES_REF: u16 = 2;
    /// A class, interface or object is declared: `a` its fully qualified name, `b` its simple
    /// name, `c` the simple names of its supertypes, comma-separated; `n` is `ClassFlags`.
    pub const CLASS: u16 = 3;
}

/// Bits of a `RES_DEF` fact's `n`.
pub mod res_flags {
    /// `translatable="false"`.
    pub const NOT_TRANSLATABLE: u64 = 1;
    /// Defined by a file of its own (`res/drawable/x.xml`), not an entry in a values file.
    pub const FILE: u64 = 2;
    /// An `@+id/…` in a layout.
    pub const INLINE_ID: u64 = 4;
    /// Bits 8..14: the quantities a `<plurals>` defines (zero, one, two, few, many, other).
    pub const QUANTITY_SHIFT: u32 = 8;
}

/// Bits of a `CLASS` fact's `n`.
pub mod class_flags {
    pub const ABSTRACT: u64 = 1;
    pub const INTERFACE: u64 = 2;
    pub const OBJECT: u64 = 4;
    pub const PRIVATE: u64 = 8;
    pub const INNER: u64 = 16;
    /// Nested in another class or object.
    pub const NESTED: u64 = 32;
}

pub struct Project<'a> {
    pub files: &'a [SourceFile],
    /// Directories that hold a Gradle build file, relative to the root (`""` for the root itself),
    /// sorted. A file belongs to the nearest such directory above it.
    pub modules: &'a [String],
    /// Whether the project has a Gradle version catalog (`gradle/libs.versions.toml`).
    pub has_version_catalog: bool,
    pub min_sdk: u32,
    facts: Vec<Fact>,
    bytes: Vec<u8>,
    mentions: HashSet<u64, IdHash>,
    file_module: Vec<u32>,
    pub(crate) owner: u16,
}

impl<'a> Project<'a> {
    pub(crate) fn build(files: &'a [SourceFile], modules: &'a [String], has_version_catalog: bool, min_sdk: u32, bufs: Vec<FactBuf>) -> Project<'a> {
        let total: usize = bufs.iter().map(|b| b.facts.len()).sum();
        let total_bytes: usize = bufs.iter().map(|b| b.bytes.len()).sum();
        let mut facts = Vec::with_capacity(total);
        let mut bytes = Vec::with_capacity(total_bytes);
        let mut mentions: HashSet<u64, IdHash> = HashSet::default();
        for b in bufs {
            let base = bytes.len() as u32;
            bytes.extend_from_slice(&b.bytes);
            facts.extend(b.facts.into_iter().map(|mut f| {
                f.a.start += base;
                f.b.start += base;
                f.c.start += base;
                f.ignore.start += base;
                f
            }));
            if mentions.is_empty() {
                mentions = b.mentions;
            } else {
                mentions.extend(b.mentions);
            }
        }
        // Sorted, so that what a check sees does not depend on which thread saw which file.
        facts.sort_unstable_by_key(|f| (f.owner, f.tag, f.file, f.off));
        let file_module = files.iter().map(|f| module_of(modules, &f.rel)).collect();
        Project { files, modules, has_version_catalog, min_sdk, facts, bytes, mentions, file_module, owner: 0 }
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The bytes of one of a fact's strings.
    #[inline]
    pub fn s(&self, s: Str) -> &[u8] {
        &self.bytes[s.start as usize..(s.start + s.len) as usize]
    }

    #[inline]
    pub fn str(&self, s: Str) -> &str {
        std::str::from_utf8(self.s(s)).unwrap_or("")
    }

    fn range(&self, owner: u16, tag: u16) -> &[Fact] {
        let lo = self.facts.partition_point(|f| (f.owner, f.tag) < (owner, tag));
        let hi = self.facts.partition_point(|f| (f.owner, f.tag) <= (owner, tag));
        &self.facts[lo..hi]
    }

    /// The facts the running check recorded under a tag, ordered by file and position.
    pub fn own(&self, tag: u16) -> &[Fact] {
        self.range(self.owner, tag)
    }

    /// The shared facts under a tag (`core::RES_DEF`, …), ordered by file and position.
    pub fn core(&self, tag: u16) -> &[Fact] {
        self.range(CORE, tag)
    }

    /// Whether any Kotlin code mentions this name after a dot (`R.string.NAME`, `Alias.NAME`), or
    /// a check noted it with `out.mention`. Never wrong when it says no.
    pub fn mentioned(&self, name: &[u8]) -> bool {
        self.mentions.contains(&crate::rules::name_hash(name))
    }

    /// The module a file belongs to, as an index into `modules`.
    #[inline]
    pub fn module(&self, file: u32) -> u32 {
        self.file_module[file as usize]
    }

    pub fn path(&self, file: u32) -> &str {
        &self.files[file as usize].rel
    }
}

/// The index of the deepest module directory that is a prefix of a path.
fn module_of(modules: &[String], rel: &str) -> u32 {
    let mut dir = rel;
    loop {
        dir = match dir.rfind('/') {
            Some(i) => &dir[..i],
            None => "",
        };
        if let Ok(i) = modules.binary_search_by(|m| m.as_str().cmp(dir)) {
            return i as u32;
        }
        if dir.is_empty() {
            return u32::MAX;
        }
    }
}

/// Where a project check reports.
pub struct ProjectSink<'p> {
    pub(crate) issues: &'static [&'static RuleMeta],
    pub(crate) base: u16,
    pub(crate) bytes: &'p [u8],
    pub(crate) findings: Vec<Finding>,
}

impl ProjectSink<'_> {
    fn issue_index(&self, issue: &'static RuleMeta) -> u16 {
        let i = self.issues.iter().position(|m| std::ptr::eq(*m, issue)).expect("a check reports only the issues it lists in issues()");
        self.base + i as u16
    }

    /// Report an issue at the place a fact was recorded, unless it is suppressed there.
    pub fn report(&mut self, issue: &'static RuleMeta, at: &Fact, msg: impl Into<String>) {
        let ignore = &self.bytes[at.ignore.start as usize..(at.ignore.start + at.ignore.len) as usize];
        if !ignore.is_empty() && ignore.split(|&b| b == b',').any(|id| id == issue.id.as_bytes() || id.eq_ignore_ascii_case(b"all")) {
            return;
        }
        let rule = self.issue_index(issue);
        self.findings.push(Finding { rule, file: at.file, line: at.line, col: at.col, msg: msg.into(), anchor: at.anchor });
    }

    /// Report an issue about a file as a whole.
    pub fn report_file(&mut self, issue: &'static RuleMeta, file: u32, msg: impl Into<String>) {
        let rule = self.issue_index(issue);
        self.findings.push(Finding { rule, file, line: 1, col: 1, msg: msg.into(), anchor: 0 });
    }
}
