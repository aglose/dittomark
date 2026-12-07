//! A dittomark plugin: rules in a shared library that dittomark loads at run time, without being
//! rebuilt. Build it and run dittomark with it:
//!
//!     cargo build --release --example example_plugin
//!     dittomark check PROJECT --plugin target/release/examples/libexample_plugin.dylib   # .so on Linux
//!
//! In your own crate: `crate-type = ["cdylib"]`, `dittomark` as a dependency, and this file's last
//! line.

use dittomark::rules::prelude::*;

// Three rules written against the Detector- and Rule-shaped API (`dittomark::api`): in a plugin,
// their type queries are answered by the dittomark that loads it, and the XML detector reads the
// resource files dittomark hands over.
#[path = "ported/mod.rs"]
mod ported;

/// Forbids `GlobalScope.launch { … }` / `GlobalScope.async { … }`. An option, `allowAsync`,
/// read from the detekt-style configuration under `example-plugin: NoGlobalScopeLaunch:`.
#[derive(Default)]
struct NoGlobalScopeLaunch {
    allow_async: bool,
}

static META: RuleMeta = RuleMeta {
    id: "NoGlobalScopeLaunch",
    origin: Origin::Custom,
    set: "example-plugin",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

impl KtRule for NoGlobalScopeLaunch {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_async = cfg.bool("allowAsync", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((receiver, selector)) = qualified_parts(f, n) else { return };
        if f.text(receiver) != b"GlobalScope" || f.tree.k(selector) != K::Call {
            return;
        }
        let name = callee_name(f, selector).unwrap_or(b"");
        if name == b"launch" || (name == b"async" && !self.allow_async) {
            out.node(f, n, format!("Don't start coroutines in GlobalScope (`GlobalScope.{}`).", String::from_utf8_lossy(name)));
        }
    }
}

dittomark::export_plugin!("example-plugin", "1.0.0", |registry| {
    registry.kt.push(Box::new(NoGlobalScopeLaunch::default()));
    ported::register(registry);
});
