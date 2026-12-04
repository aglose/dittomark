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
//! Writing one: a crate with `crate-type = ["cdylib"]`, depending on `dittomark`, whose rules are
//! ordinary `KtRule`s, and one line: `dittomark::export_plugin!(|registry| { registry.kt.push(…) });`.
//! Loading one: `plugins = ["path/to/libmy_rules.dylib"]` in `dittomark.toml`, or `--plugin PATH`.

use crate::kotlin::{KtFile, KtWorkspace, K};
use crate::rules::{LintCheck, Origin, Registry, RuleMeta, Severity, Sink};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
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

// SAFETY: the pointers in these structs point at data the plugin leaks for the life of the
// process and never changes after building it.
unsafe impl Send for PluginV1 {}
unsafe impl Sync for PluginV1 {}
unsafe impl Send for RuleInfoV1 {}
unsafe impl Sync for RuleInfoV1 {}

// ---------------------------------------------------------------------------------------------
// The host side: loading a plugin and running it as one more check.

#[cfg(unix)]
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[cfg(unix)]
const RTLD_NOW: c_int = 2;

/// A loaded plugin, as a check of dittomark's: its rules are its issues.
pub struct Plugin {
    api: &'static PluginV1,
    metas: &'static [&'static RuleMeta],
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

/// Load a plugin. The library stays loaded for the life of the process.
pub fn load(path: &Path) -> Result<Plugin, String> {
    #[cfg(not(unix))]
    {
        return Err(format!("{}: plugins are supported on macOS and Linux", path.display()));
    }
    #[cfg(unix)]
    {
        let c = CString::new(path.as_os_str().to_string_lossy().as_bytes()).map_err(|_| format!("{}: bad path", path.display()))?;
        // SAFETY: dlopen/dlsym are called with valid NUL-terminated strings; the symbol's type is
        // the one the interface defines, and its version is checked before anything else is read.
        unsafe {
            let handle = dlopen(c.as_ptr(), RTLD_NOW);
            if handle.is_null() {
                return Err(format!("{}: {}", path.display(), cstr(dlerror())));
            }
            let sym = dlsym(handle, c"dittomark_plugin_v1".as_ptr());
            if sym.is_null() {
                return Err(format!("{}: not a dittomark plugin (no `dittomark_plugin_v1`)", path.display()));
            }
            let entry: extern "C" fn() -> *const PluginV1 = std::mem::transmute(sym);
            let api = &*entry();
            if api.abi != ABI {
                return Err(format!("{}: plugin interface version {} (this dittomark speaks {})", path.display(), api.abi, ABI));
            }
            let infos = std::slice::from_raw_parts(api.rules, api.rule_count as usize);
            let name = cstr(api.name);
            let set_default: &'static str = Box::leak(name.clone().into_boxed_str());
            let metas: Vec<&'static RuleMeta> = infos
                .iter()
                .map(|r| {
                    let set = cstr(r.set);
                    &*Box::leak(Box::new(RuleMeta {
                        id: Box::leak(cstr(r.id).into_boxed_str()),
                        origin: Origin::Custom,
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
            Ok(Plugin { api, metas: Box::leak(metas.into_boxed_slice()), version: cstr(api.version), name })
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

impl LintCheck for Plugin {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        self.metas
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let enabled: Vec<u8> = self.metas.iter().map(|m| out.is_enabled(m) as u8).collect();
        if !enabled.iter().any(|&e| e != 0) {
            return;
        }
        let mut c = Collected { found: Vec::new() };
        (self.api.check)(f.path.as_ptr(), f.path.len(), f.src.as_ptr(), f.src.len(), f.script as u8, enabled.as_ptr(), collect, &mut c as *mut Collected as *mut c_void);
        for (rule, off, line, col, msg) in c.found {
            let Some(&meta) = self.metas.get(rule as usize) else { continue };
            let off = off.min(f.src.len() as u32);
            let node = node_at(f, off);
            if line == 0 {
                out.report(meta, node, off, msg);
            } else {
                out.report_line_col(meta, node, line, col, msg);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The plugin side: what `export_plugin!` builds.

/// The plugin's half, built once from its registration function.
pub struct Exported {
    registry: Registry,
    infos: Vec<RuleInfoV1>,
    api: PluginV1,
}

thread_local! {
    static WORKSPACE: std::cell::RefCell<KtWorkspace> = std::cell::RefCell::new(KtWorkspace::default());
}

/// Build the exported interface. Called by `export_plugin!`; not for direct use.
#[doc(hidden)]
pub fn __build(name: &str, version: &str, register: fn(&mut Registry), configure: extern "C" fn(*const u8, usize), check: extern "C" fn(*const u8, usize, *const u8, usize, u8, *const u8, ReportFn, *mut c_void)) -> Exported {
    let mut registry = Registry { kt: Vec::new(), checks: Vec::new() };
    register(&mut registry);
    let leak = |s: &str| CString::new(s).unwrap_or_default().into_raw() as *const c_char;
    let infos: Vec<RuleInfoV1> = registry
        .kt
        .iter()
        .map(|r| {
            let m = r.meta();
            RuleInfoV1 {
                id: leak(m.id),
                set: leak(m.set),
                severity: match m.severity {
                    Severity::Info => 0,
                    Severity::Warning => 1,
                    Severity::Error => 2,
                },
                default_active: m.default_active as u8,
            }
        })
        .collect();
    let api = PluginV1 { abi: ABI, name: leak(name), version: leak(version), rule_count: infos.len() as u32, rules: std::ptr::null(), configure, check };
    let mut e = Exported { registry, infos, api };
    e.api.rules = e.infos.as_ptr();
    e
}

impl Exported {
    pub fn api(&'static self) -> *const PluginV1 {
        &self.api
    }

    /// `PluginV1::configure`: give each rule its options from the YAML.
    #[doc(hidden)]
    pub fn __configure(&mut self, yaml: &str) {
        let doc = crate::yaml::parse(yaml);
        for r in self.registry.kt.iter_mut() {
            let m = r.meta();
            let node = doc.get(m.set).and_then(|s| s.get(m.id));
            let cfg = crate::config::RuleConfig::for_node(node);
            r.configure(&cfg);
        }
    }

    /// `PluginV1::check`: parse the file and run the plugin's rules over it.
    #[doc(hidden)]
    pub fn __check(&self, path: &str, src: &[u8], script: bool, enabled: &[u8], report: ReportFn, ctx: *mut c_void) {
        WORKSPACE.with(|ws| {
            let mut ws = ws.borrow_mut();
            if script {
                ws.parse_script(src);
            } else {
                ws.parse(src);
            }
            let mut f = KtFile::new(path, src, &ws.lexed, &ws.tree);
            f.script = script;
            let mut sink = Sink::new();
            for (i, r) in self.registry.kt.iter().enumerate() {
                if enabled.get(i).copied().unwrap_or(0) == 0 {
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
            for raw in sink.raw.drain(..) {
                let (line, col) = if raw.line == crate::rules::FILE_LEVEL { (0, 0) } else { (raw.line, raw.col) };
                report(ctx, raw.rule as u32, raw.off, line, col, raw.msg.as_ptr(), raw.msg.len());
            }
        });
    }
}

/// Export this crate's rules as a dittomark plugin. In a `cdylib` crate:
///
/// ```ignore
/// dittomark::export_plugin!("my-rules", "1.0.0", |registry| {
///     registry.kt.push(Box::new(MyRule::default()));
/// });
/// ```
#[macro_export]
macro_rules! export_plugin {
    ($name:expr, $version:expr, $register:expr) => {
        static __DITTOMARK_PLUGIN: std::sync::OnceLock<std::sync::Mutex<&'static mut $crate::plugin::Exported>> = std::sync::OnceLock::new();
        static __DITTOMARK_READ: std::sync::OnceLock<&'static $crate::plugin::Exported> = std::sync::OnceLock::new();

        fn __dittomark_get() -> &'static $crate::plugin::Exported {
            __DITTOMARK_READ.get_or_init(|| {
                let lock = __DITTOMARK_PLUGIN.get_or_init(|| {
                    let register: fn(&mut $crate::rules::Registry) = $register;
                    std::sync::Mutex::new(Box::leak(Box::new($crate::plugin::__build($name, $version, register, __dittomark_configure, __dittomark_check))))
                });
                let guard = lock.lock().unwrap();
                // SAFETY: after configuration the plugin is only read; the mutable reference
                // lives on in the mutex, which nothing locks again once this is set.
                unsafe { &*(&**guard as *const $crate::plugin::Exported) }
            })
        }

        extern "C" fn __dittomark_configure(yaml: *const u8, len: usize) {
            // SAFETY: the host passes `len` readable bytes.
            let text = unsafe { std::slice::from_raw_parts(yaml, len) };
            let text = std::str::from_utf8(text).unwrap_or("");
            let lock = __DITTOMARK_PLUGIN.get_or_init(|| {
                let register: fn(&mut $crate::rules::Registry) = $register;
                std::sync::Mutex::new(Box::leak(Box::new($crate::plugin::__build($name, $version, register, __dittomark_configure, __dittomark_check))))
            });
            lock.lock().unwrap().__configure(text);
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

        #[no_mangle]
        pub extern "C" fn dittomark_plugin_v1() -> *const $crate::plugin::PluginV1 {
            __dittomark_get().api()
        }
    };
}

impl Exported {
    #[doc(hidden)]
    pub fn rule_count(&self) -> usize {
        self.infos.len()
    }
}
