//! The Detector- and Rule-shaped API (`dittomark::api`): the three ported rules of
//! `examples/ported/` on `tests/fixtures/ported`, their configuration and suppression, the type
//! queries' three answers, and `dittomark parity --custom` against the originals' reports.

#[path = "../examples/ported/mod.rs"]
mod ported;

use dittomark::api::lint::{detector, Category, Detector, Issue, JavaContext, Severity, Uast};
use dittomark::config::Config;
use dittomark::engine::Engine;
use dittomark::rules::Registry;
use std::path::{Path, PathBuf};

/// A detector that says, for every class, what the type queries answer about it.
struct Probe;

static PROBE: Issue = Issue::create("TypeQueryProbe", "Probe", "Reports the type queries' answers.", Category::LINT, 1, Severity::Info).disabled_by_default();
static PROBES: &[&Issue] = &[&PROBE];

fn say(a: Option<bool>) -> &'static str {
    match a {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

impl Detector for Probe {
    fn issues(&self) -> &'static [&'static Issue] {
        PROBES
    }

    fn applicable_uast_types(&self) -> &'static [Uast] {
        &[Uast::Class]
    }

    fn visit_class(&self, cx: &mut JavaContext, class: u32) {
        let base = cx.is_subtype_of(class, "p.Base");
        let marker = cx.has_annotation(class, "p.Marker");
        let anns = cx.annotations(class).map(|a| a.join(",")).unwrap_or_else(|| "unknown".into());
        let at = cx.name_location(class);
        cx.report(&PROBE, at, format!("Base: {}, Marker: {}, annotations: {}", say(base), say(marker), anns));
    }
}

fn register(r: &mut Registry) {
    ported::register(r);
    r.checks.push(detector(Probe));
}

const IDS: &[&str] = &["DesignSystemComposable", "DesignSystemDialog", "NoInitBlockWithInject", "SemanticColorToken"];

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ported")
}

/// Run the registered rules named `only` on `root`, with a detekt-style configuration.
fn run(root: &Path, only: &[&str], yaml: &str) -> Vec<String> {
    dittomark::rules::extend_registry(register);
    let mut cfg = Config::new(root.to_path_buf());
    cfg.only = only.iter().map(|s| s.to_string()).collect();
    cfg.detekt_text = yaml.to_string();
    cfg.detekt = dittomark::yaml::parse(yaml);
    let run = Engine::new(cfg).run();
    let mut out: Vec<String> = run.findings.iter().map(|f| format!("{}:{}:{} {} {}", run.files[f.file as usize].rel, f.line, f.col, run.metas[f.rule as usize].id, f.msg)).collect();
    out.sort();
    out
}

#[test]
fn the_ported_rules_report_what_their_originals_do() {
    let found = run(&fixture(), IDS, "");
    let expected = [
        "app/src/main/java/com/example/Injected.kt:15:5 NoInitBlockWithInject `Cache` has an `@Inject` constructor: move the work of its `init` block out of construction.",
        "app/src/main/java/com/example/Injected.kt:6:5 NoInitBlockWithInject `Repository` has an `@Inject` constructor: move the work of its `init` block out of construction.",
        "app/src/main/java/com/example/Screens.kt:11:5 DesignSystemComposable Use `DsButton` from the design system instead of Material's `Button`",
        "app/src/main/java/com/example/Screens.kt:12:5 DesignSystemComposable Use `DsOutlinedButton` from the design system instead of Material's `OutlinedButton`",
        "app/src/main/java/com/example/Screens.kt:14:5 DesignSystemDialog Use `DsDialog` instead of `AlertDialog.Builder`",
        "app/src/main/res/layout/screen.xml:12:28 SemanticColorToken Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/blue_500`",
        "app/src/main/res/layout/screen.xml:24:19 SemanticColorToken Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/palette_brand`",
        "app/src/main/res/layout/screen.xml:7:25 SemanticColorToken Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/grey_50`",
        "app/src/main/res/values/styles.xml:4:9 SemanticColorToken Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/blue_700`",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_detekt_shaped_rule_reads_its_options_and_switch_from_the_detekt_configuration() {
    // Another annotation: only the class whose constructor carries it.
    let found = run(&fixture(), &["NoInitBlockWithInject"], "team-rules:\n  NoInitBlockWithInject:\n    injectAnnotations: ['com.example.ds.Inject']\n");
    assert_eq!(found, ["app/src/main/java/com/example/Injected.kt:27:5 NoInitBlockWithInject `OtherInject` has an `@Inject` constructor: move the work of its `init` block out of construction."]);
    // `active: false` turns it off (`--only` would turn it back on, as for detekt's rules).
    dittomark::rules::extend_registry(register);
    let mut cfg = Config::new(fixture());
    cfg.detekt = dittomark::yaml::parse("team-rules:\n  NoInitBlockWithInject:\n    active: false\n");
    let engine = Engine::new(cfg);
    let i = engine.metas.iter().position(|m| m.id == "NoInitBlockWithInject").unwrap();
    assert!(!engine.states[i].active);
    // `excludes` keeps it out of files.
    let found = run(&fixture(), &["NoInitBlockWithInject"], "team-rules:\n  NoInitBlockWithInject:\n    excludes: ['**/Injected.kt']\n");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn type_queries_answer_yes_no_or_unknown() {
    let dir = std::env::temp_dir().join(format!("dittomark-api-probe-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/P.kt"),
        "package p\n\nannotation class Marker\n\nopen class Base\n\n@Marker\nclass Direct : Base()\n\nclass Indirect : Direct2()\n\nopen class Direct2 : Base()\n\nclass Other\n\n@Unknown\nclass Unresolved : Missing()\n",
    )
    .unwrap();
    let found = run(&dir, &["TypeQueryProbe"], "");
    let _ = std::fs::remove_dir_all(&dir);
    let expected = [
        "src/P.kt:10:7 TypeQueryProbe Base: yes, Marker: no, annotations: ",
        "src/P.kt:12:12 TypeQueryProbe Base: yes, Marker: no, annotations: ",
        "src/P.kt:14:7 TypeQueryProbe Base: no, Marker: no, annotations: ",
        "src/P.kt:17:7 TypeQueryProbe Base: unknown, Marker: unknown, annotations: unknown",
        // An annotation class's supertype `kotlin.Annotation` is not known without the standard
        // library: whether it is a `Base` cannot be told.
        "src/P.kt:3:18 TypeQueryProbe Base: unknown, Marker: no, annotations: ",
        "src/P.kt:5:12 TypeQueryProbe Base: yes, Marker: no, annotations: ",
        "src/P.kt:8:7 TypeQueryProbe Base: yes, Marker: yes, annotations: p.Marker",
    ];
    assert_eq!(found, expected);
}

/// `dittomark parity --custom`, as a rule crate's own `dittomark` runs it: the ports against the
/// originals' reports, every finding matched.
#[test]
fn parity_compares_custom_ids_with_the_originals_reports() {
    let root = fixture();
    let out = std::env::temp_dir().join(format!("dittomark-api-parity-{}.txt", std::process::id()));
    let args = |report: &str, file: &str| -> Vec<String> {
        ["dittomark", "parity", root.to_str().unwrap(), "--custom", report, root.join(file).to_str().unwrap(), "--output", out.to_str().unwrap(), "--quiet"].iter().map(|s| s.to_string()).collect()
    };
    let lint = dittomark::cli::run_with(args("--lint-report", "lint-results.xml"), register);
    let table = std::fs::read_to_string(&out).unwrap();
    assert_eq!(lint, 0, "{table}");
    for id in ["DesignSystemComposable", "DesignSystemDialog", "SemanticColorToken"] {
        assert!(table.lines().any(|l| l.starts_with(id) && l.ends_with("exact")), "{id} not exact:\n{table}");
    }
    // A built-in rule is not compared, and the probe (off by default) does not run.
    assert!(!table.contains("TypeQueryProbe") && !table.contains("HardcodedText"), "{table}");
    let detekt = dittomark::cli::run_with(args("--detekt-report", "detekt-results.xml"), register);
    let table = std::fs::read_to_string(&out).unwrap();
    let _ = std::fs::remove_file(&out);
    assert_eq!(detekt, 0, "{table}");
    assert!(table.lines().any(|l| l.starts_with("NoInitBlockWithInject") && l.ends_with("exact")), "{table}");
}
