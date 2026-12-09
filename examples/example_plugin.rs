//! A greenlight plugin: rules in a shared library that greenlight loads at run time, without being
//! rebuilt. Build it and run greenlight with it:
//!
//!     cargo build --release --example example_plugin
//!     greenlight check PROJECT --plugin target/release/examples/libexample_plugin.dylib   # .so on Linux
//!
//! In your own crate: `crate-type = ["cdylib"]`, `greenlight` as a dependency, and this file's last
//! line.

use greenlight::api::ktlint::{ktlint_rule, KtlintContext, KtlintRule};
use greenlight::api::lint::{detector, Category, Detector, Issue, JavaContext, ProjectContext, Uast};
use greenlight::rules::prelude::*;

// Three rules written against the Detector- and Rule-shaped API (`greenlight::api`): in a plugin,
// their type queries are answered by the greenlight that loads it, and the XML detector reads the
// resource files greenlight hands over.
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

static NO_TODO_META: RuleMeta = RuleMeta {
    id: "example:no-todo",
    origin: Origin::Ktlint,
    set: "example",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

struct NoTodoComment;

impl KtlintRule for NoTodoComment {
    fn meta(&self) -> &'static RuleMeta {
        &NO_TODO_META
    }

    fn check(&self, cx: &mut KtlintContext<'_, '_>) {
        let word = cx.prop("ktlint_example_forbid_word").unwrap_or("TODO");
        let src = cx.src();
        for c in cx.comments() {
            let Ok(text) = std::str::from_utf8(&src[c.start as usize..c.end as usize]) else { continue };
            if let Some(pos) = text.find(word) {
                cx.report(c.start + pos as u32, format!("Forbidden `{word}` comment."));
            }
        }
    }
}

static EXAMPLE_DUP_CLASS: Issue = Issue::create(
    "ExampleDuplicateClass",
    "Duplicate class declaration",
    "Two class declarations share the same simple name.",
    Category::CORRECTNESS,
    6,
    Severity::Warning,
)
.disabled_by_default();

static EXAMPLE_DUP_ISSUES: &[&Issue] = &[&EXAMPLE_DUP_CLASS];

struct DuplicateClassDetector;

impl Detector for DuplicateClassDetector {
    fn issues(&self) -> &'static [&'static Issue] {
        EXAMPLE_DUP_ISSUES
    }

    fn applicable_uast_types(&self) -> &'static [Uast] {
        &[Uast::Class]
    }

    fn visit_class(&self, cx: &mut JavaContext, class: u32) {
        let Some(name_node) = cx.file().name_node(class) else { return };
        let name = cx.file().text(name_node);
        let off = cx.file().span(name_node).0;
        cx.record_fact(0, class, off, name, b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn after_check_project(&self, cx: &mut ProjectContext) {
        let facts = cx.facts(0);
        let mut by_name: std::collections::HashMap<&str, Vec<_>> = std::collections::HashMap::new();
        for f in &facts {
            by_name.entry(f.a_str()).or_default().push(f);
        }
        for (name, group) in by_name {
            if group.len() > 1 {
                for f in group {
                    cx.report_fact(&EXAMPLE_DUP_CLASS, f, format!("Duplicate class `{name}`."));
                }
            }
        }
    }
}

greenlight::export_plugin!("example-plugin", "1.0.0", |registry| {
    registry.kt.push(Box::new(NoGlobalScopeLaunch::default()));
    registry.checks.push(ktlint_rule(NoTodoComment));
    registry.checks.push(detector(DuplicateClassDetector));
    ported::register(registry);
});
