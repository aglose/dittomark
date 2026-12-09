//! A `greenlight` with a rule of its own, written in Rust against the same API as greenlight's built-in
//! rules. Build and run it as you would `greenlight`:
//!
//!     cargo run --release --example custom_greenlight -- check PROJECT_DIR
//!
//! In your own crate this is `src/main.rs`, with `greenlight` as a dependency.

use greenlight::rules::prelude::*;

/// Forbids `GlobalScope.launch { … }` and `GlobalScope.async { … }`: coroutines that outlive
/// whatever started them.
#[derive(Default)]
struct NoGlobalScopeLaunch;

static META: RuleMeta = RuleMeta {
    id: "NoGlobalScopeLaunch",
    origin: Origin::Custom,
    set: "example",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**"],
    aliases: &[],
};

impl KtRule for NoGlobalScopeLaunch {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    // Called for every `a.b(…)` in every file, in the same pass as every other rule.
    fn kinds(&self) -> &'static [K] {
        &[K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((receiver, selector)) = qualified_parts(f, n) else { return };
        if f.text(receiver) != b"GlobalScope" || f.tree.k(selector) != K::Call {
            return;
        }
        let name = callee_name(f, selector).unwrap_or(b"");
        if name == b"launch" || name == b"async" {
            out.node(f, n, format!("Don't start coroutines in GlobalScope (`GlobalScope.{}`): use a scope that is cancelled with its owner.", String::from_utf8_lossy(name)));
        }
    }
}

fn main() {
    std::process::exit(greenlight::cli::run_with(std::env::args().collect(), |registry| {
        registry.kt.push(Box::new(NoGlobalScopeLaunch));
    }));
}
