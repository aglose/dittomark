//! The `dittomark` command line: `crate::cli::run` is what the `dittomark` binary runs, and
//! `crate::cli::run_with` is how a crate builds a `dittomark` that also runs its own rules.

use crate::baseline::Baseline;
use crate::config::Config;
use crate::engine::{Engine, Run};
use crate::kotlin::{KtFile, KtWorkspace, K};
use crate::oracle;
use crate::report::{self, Format};
use crate::rules::Origin;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

const USAGE: &str = "\
dittomark: detekt's and Android lint's rules as one fast check.

Usage:
  dittomark check [ROOT] [options]      Check the project; exit 1 if there are findings the baseline doesn't hold
  dittomark fix [ROOT] [options]        Format Kotlin files with ktlint's standard fixers (--dry-run to check only)
  dittomark baseline [ROOT] [options]   Write the baseline from the current findings, or with
                                     --import GLOB, from the baselines of detekt, lint and ktlint
  dittomark rules [--unported]          List every rule, and whether it is implemented (or only those
                                     that are not, with the reason)
  dittomark parity [ROOT] [options]     Compare with detekt's / lint's own reports
  dittomark model [ROOT]                Ask Gradle for the compile classpaths the type rules read
                                     (`dittomark model --help`)
  dittomark dump FILE [--leaves|--psi]  Print a Kotlin file's syntax tree (or ktlint's leaves, or
                                     the compiler's tree as ktlint walks it)
  dittomark parse-check PATH...         Parse Kotlin files and report syntax errors
  dittomark test-rules PACK...          Run the examples in custom rule packs

Options:
  --config FILE          dittomark.toml (default: ROOT/dittomark.toml, if there is one)
  --detekt-config FILE   A detekt configuration file to read rules' settings from; several,
                         separated by `,` or `;`, are merged in order (later files win)
  --all-rules            Turn on every detekt rule, as detekt's --all-rules does
  --no-default-config    Only rules the detekt configuration turns on are active
  --ktlint               Run ktlint's rules too, as each file's .editorconfig says
  --include GLOB         Check only files matching (may repeat)
  --exclude GLOB         Skip files matching (may repeat)
  --baseline FILE        The baseline file (default: from dittomark.toml)
  --no-baseline          Report every finding
  --strict               Also fail if the baseline holds findings that are gone
  --import GLOB          baseline: take the entries of existing detekt-baseline.xml, lint-baseline.xml
                         and ktlint-baseline.xml files (told apart by content; GLOB is a path or a glob
                         over the root, `**/*baseline.xml`, may repeat) into the baseline, each matched
                         as its tool matches; the entries of rules that do not run are kept, and those
                         that match nothing listed. --output FILE writes that report to a file
  --only RULE[,RULE]     Run only these rules
  --only-set SET         Run only the rules of one rule set (e.g. Compose, style)
  --min-sdk N            minSdkVersion, for the lint checks that need it (default: the manifest's)
  --target-sdk N         targetSdkVersion, likewise
  --lint-config FILE     A lint.xml to read issues' severities and ignored paths from
  --rules PACK           A custom rule pack (YAML) to run as well (may repeat)
  --plugin LIB           A rule plugin (shared library) to run as well (may repeat)
  --import-lint FILE     Also take findings from a real lint XML report (may repeat)
  --import-detekt FILE   Also take findings from a real detekt checkstyle report (may repeat)
  --format FORMAT        text (default), github, json, sarif
  --output FILE          Write the report there instead of to standard output
  --threads N            Worker threads (default: one per core)
  --classpath FILE       A file listing the libraries the code compiles against, for the rules that need types
                         (default: from the model `dittomark model` wrote)
  --no-cache             Read those libraries afresh, and keep nothing of them for the next run
  --stats                Print timings and counts to standard error
  --quiet                Print nothing but the report
Parity options:
  --detekt-report FILE   detekt's checkstyle (XML) report
  --lint-report FILE     A lint XML report or lint baseline (may repeat, one per module)
  --ktlint-report FILE   ktlint's checkstyle (XML) report (ktlint --reporter=checkstyle)
  --lint-base DIR        The directory every lint report's relative paths start from (default:
                         a baseline's own directory, the root for other reports)
  --all                  List rules dittomark doesn't implement too
  --examples             Show a few of the findings that differ
  --custom               Compare only rules that are not dittomark's own and are on: those of
                         --rules packs, --plugin libraries and a rule crate's `cli::run_with`; lint
                         issues with --lint-report, the others with --detekt-report (with --only,
                         those of them it names)
";

struct Args {
    root: PathBuf,
    config: Option<PathBuf>,
    detekt_config: Option<PathBuf>,
    all_rules: bool,
    no_default_config: bool,
    include: Vec<String>,
    exclude: Vec<String>,
    baseline: Option<PathBuf>,
    no_baseline: bool,
    strict: bool,
    import: Vec<String>,
    only: Vec<String>,
    only_sets: Vec<String>,
    min_sdk: Option<u32>,
    target_sdk: Option<u32>,
    lint_config: Option<PathBuf>,
    rule_packs: Vec<PathBuf>,
    plugins: Vec<PathBuf>,
    import_lint: Vec<PathBuf>,
    import_detekt: Vec<PathBuf>,
    format: Format,
    output: Option<PathBuf>,
    threads: usize,
    classpath: Vec<PathBuf>,
    stats: bool,
    no_cache: bool,
    quiet: bool,
    detekt_report: Option<PathBuf>,
    lint_reports: Vec<PathBuf>,
    ktlint_report: Option<PathBuf>,
    ktlint: bool,
    lint_base: Option<String>,
    all: bool,
    examples: bool,
    /// `parity --custom`: compare only the rules that are not dittomark's own.
    custom: bool,
    unported: bool,
    /// `dump --leaves`: print ktlint's leaves (white space and comments included) instead of the tree.
    leaves: bool,
    /// `dump --psi`: print the compiler's tree as ktlint walks it (every element and leaf).
    psi: bool,
    /// `fix --dry-run`: report files that would change without modifying them (exit 1 if any).
    dry_run: bool,
    rest: Vec<String>,
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        root: PathBuf::from("."),
        config: None,
        detekt_config: None,
        all_rules: false,
        no_default_config: false,
        include: Vec::new(),
        exclude: Vec::new(),
        baseline: None,
        no_baseline: false,
        strict: false,
        import: Vec::new(),
        only: Vec::new(),
        only_sets: Vec::new(),
        min_sdk: None,
        target_sdk: None,
        lint_config: None,
        rule_packs: Vec::new(),
        plugins: Vec::new(),
        import_lint: Vec::new(),
        import_detekt: Vec::new(),
        format: Format::Text,
        output: None,
        threads: 0,
        classpath: Vec::new(),
        stats: false,
        no_cache: false,
        quiet: false,
        detekt_report: None,
        lint_reports: Vec::new(),
        ktlint_report: None,
        ktlint: false,
        lint_base: None,
        all: false,
        examples: false,
        custom: false,
        unported: false,
        leaves: false,
        psi: false,
        dry_run: false,
        rest: Vec::new(),
    };
    let mut i = 0;
    let mut root_set = false;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = || -> Result<String, String> {
            i += 1;
            args.get(i).cloned().ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg {
            "--config" => a.config = Some(PathBuf::from(value()?)),
            "--detekt-config" => a.detekt_config = Some(PathBuf::from(value()?)),
            "--all-rules" => a.all_rules = true,
            "--no-default-config" => a.no_default_config = true,
            "--include" => a.include.extend(split_globs(&value()?)),
            "--exclude" => a.exclude.extend(split_globs(&value()?)),
            "--baseline" => a.baseline = Some(PathBuf::from(value()?)),
            "--no-baseline" => a.no_baseline = true,
            "--strict" => a.strict = true,
            "--import" => a.import.extend(split_globs(&value()?)),
            "--only" => a.only = value()?.split(',').map(|s| s.trim().to_string()).collect(),
            "--only-set" => a.only_sets.extend(value()?.split(',').map(|s| s.trim().to_string())),
            "--min-sdk" => a.min_sdk = Some(value()?.parse().map_err(|_| "--min-sdk needs a number".to_string())?),
            "--target-sdk" => a.target_sdk = Some(value()?.parse().map_err(|_| "--target-sdk needs a number".to_string())?),
            "--lint-config" => a.lint_config = Some(PathBuf::from(value()?)),
            "--rules" => a.rule_packs.push(PathBuf::from(value()?)),
            "--plugin" => a.plugins.push(PathBuf::from(value()?)),
            "--import-lint" => a.import_lint.push(PathBuf::from(value()?)),
            "--import-detekt" => a.import_detekt.push(PathBuf::from(value()?)),
            "--format" => {
                let v = value()?;
                a.format = Format::parse(&v).ok_or_else(|| format!("unknown format `{v}`"))?;
            }
            "--output" => a.output = Some(PathBuf::from(value()?)),
            "--threads" => a.threads = value()?.parse().map_err(|_| "--threads needs a number".to_string())?,
            "--classpath" => a.classpath.push(PathBuf::from(value()?)),
            "--stats" => a.stats = true,
            "--no-cache" => a.no_cache = true,
            "--quiet" => a.quiet = true,
            "--detekt-report" => a.detekt_report = Some(PathBuf::from(value()?)),
            "--lint-report" => a.lint_reports.push(PathBuf::from(value()?)),
            "--ktlint-report" => a.ktlint_report = Some(PathBuf::from(value()?)),
            "--ktlint" => a.ktlint = true,
            "--lint-base" => a.lint_base = Some(value()?),
            "--all" => a.all = true,
            "--unported" => a.unported = true,
            "--leaves" => a.leaves = true,
            "--psi" => a.psi = true,
            "--dry-run" => a.dry_run = true,
            "--examples" => a.examples = true,
            "--custom" => a.custom = true,
            _ if arg.starts_with("--") => return Err(format!("unknown option `{arg}`")),
            _ => {
                if !root_set {
                    a.root = PathBuf::from(arg);
                    root_set = true;
                }
                a.rest.push(arg.to_string());
            }
        }
        i += 1;
    }
    Ok(a)
}

/// The directory a user's programs keep what they can work out again in, and ours in it.
fn default_cache_dir() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        var("HOME")?.join("Library/Caches")
    } else if cfg!(windows) {
        var("LOCALAPPDATA")?
    } else {
        var("XDG_CACHE_HOME").or_else(|| var("HOME").map(|h| h.join(".cache")))?
    };
    Some(base.join("dittomark"))
}

fn build_config(a: &Args) -> Result<Config, String> {
    let root = a.root.canonicalize().map_err(|e| format!("{}: {e}", a.root.display()))?;
    let toml = a.config.clone().or_else(|| {
        let p = root.join("dittomark.toml");
        p.exists().then_some(p)
    });
    let mut cfg = match toml {
        Some(p) => Config::load(root, &p)?,
        None => Config::new(root),
    };
    if let Some(p) = &a.detekt_config {
        // Several files, separated by `,` or `;` as detekt's `--config` takes them.
        let paths: Vec<PathBuf> = p.to_string_lossy().split([',', ';']).map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from).collect();
        cfg.load_detekt_configs(&paths)?;
    }
    if a.all_rules {
        cfg.detekt_all_rules = true;
    }
    if a.ktlint || a.ktlint_report.is_some() {
        cfg.ktlint_enabled = true;
    }
    if let Some(p) = &a.lint_config {
        cfg.load_lint_xml(p)?;
    }
    if a.no_default_config {
        cfg.detekt_defaults = false;
    }
    cfg.include.extend(a.include.iter().cloned());
    cfg.exclude.extend(a.exclude.iter().cloned());
    if let Some(b) = &a.baseline {
        cfg.baseline = Some(b.clone());
    }
    if a.no_baseline {
        cfg.baseline = None;
    }
    if !a.only.is_empty() {
        cfg.only = a.only.clone();
    }
    cfg.only_sets.extend(a.only_sets.iter().cloned());
    if let Some(m) = a.min_sdk {
        cfg.min_sdk = m;
        cfg.min_sdk_known = true;
    }
    if let Some(t) = a.target_sdk {
        cfg.target_sdk = Some(t);
    }
    for p in &a.classpath {
        cfg.read_classpath_file(p);
    }
    // Where what is read from the libraries is kept: the command line's word first, then the
    // environment's, then the configuration file's, then the user's cache directory.
    if a.no_cache {
        cfg.lib_cache = None;
    } else if let Some(dir) = std::env::var_os("DITTOMARK_CACHE_DIR") {
        cfg.lib_cache = (!dir.is_empty()).then(|| PathBuf::from(dir));
    } else if !cfg.lib_cache_set {
        cfg.lib_cache = default_cache_dir();
    }
    if a.threads > 0 {
        cfg.threads = a.threads;
    }
    cfg.rule_packs.extend(a.rule_packs.iter().cloned());
    cfg.plugins.extend(a.plugins.iter().cloned());
    for p in &cfg.plugins {
        crate::plugin::load(p)?;
    }
    for p in &cfg.rule_packs {
        crate::custom::load(p)?;
    }
    cfg.import_lint.extend(a.import_lint.iter().cloned());
    cfg.import_detekt.extend(a.import_detekt.iter().cloned());
    Ok(cfg)
}

fn emit(a: &Args, text: &str) -> Result<(), String> {
    match &a.output {
        Some(p) => std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display())),
        None => {
            let out = std::io::stdout();
            let mut lock = out.lock();
            lock.write_all(text.as_bytes()).map_err(|e| e.to_string())
        }
    }
}

/// Split a comma-separated list of globs, leaving the commas of `{a,b}` alone.
fn split_globs(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn print_stats(run: &Run, engine: &Engine, setup: std::time::Duration, total: std::time::Duration) {
    let s = run.stats;
    eprintln!(
        "dittomark: {} Kotlin + {} XML + {} Gradle files, {} lines, {:.1} MB in {:.1} ms (setup {:.1} ms); {} rules on; {} findings",
        s.kotlin_files,
        s.xml_files,
        s.gradle_files,
        s.lines,
        s.bytes as f64 / 1e6,
        total.as_secs_f64() * 1e3,
        setup.as_secs_f64() * 1e3,
        engine.states.iter().filter(|st| st.active).count(),
        run.findings.len(),
    );
    if s.syntax_errors > 0 {
        eprintln!("dittomark: {} syntax errors in {} files (they are checked as far as they parse)", s.syntax_errors, s.files_with_syntax_errors);
    }
    if s.sem_files > 0 {
        let m = &s.sem;
        let pct = |a: u64, b: u64| if b == 0 { 100.0 } else { a as f64 * 100.0 / b as f64 };
        eprintln!(
            "dittomark: type rules: {} files again in {:.1} ms (declarations and libraries {:.1} ms); known: lambdas {:.1}% of {}, calls {:.1}% of {}, expression types {:.1}% of {}",
            s.sem_files,
            s.sem_pass_us as f64 / 1e3,
            s.sem_world_us as f64 / 1e3,
            pct(m.lambdas_known, m.lambdas),
            m.lambdas,
            pct(m.calls_known, m.calls),
            m.calls,
            pct(m.types_known, m.types),
            m.types,
        );
        eprintln!(
            "dittomark: type rules, summed over the threads: declarations {:.1} ms, parsing {:.1} ms, rules and resolver {:.1} ms, of which libraries {:.1} ms ({} classes, {} packages, {:.1} MB inflated)",
            s.sem_stub_us as f64 / 1e3,
            s.sem_parse_us as f64 / 1e3,
            s.sem_rules_us as f64 / 1e3,
            s.lib_us as f64 / 1e3,
            s.lib_classes,
            s.lib_packages,
            s.lib_inflated as f64 / 1e6,
        );
        if s.lib_kept > 0 || s.lib_saved {
            eprintln!(
                "dittomark: libraries: {} questions answered from the {} answers an earlier run kept; archives {}{}",
                s.lib_cached,
                s.lib_kept,
                if s.lib_opened { "opened" } else { "not opened" },
                if s.lib_saved { format!("; kept for the next run in {:.1} ms", s.lib_save_us as f64 / 1e3) } else { String::new() },
            );
        }
        let names = ["library", "lambda", "receiver", "supertype", "import", "overload", "unsupported", "unresolved"];
        let parts: Vec<String> = names.iter().zip(m.unknown.iter()).filter(|(_, n)| **n > 0).map(|(w, n)| format!("{w} {n}")).collect();
        if !parts.is_empty() {
            eprintln!("dittomark: unknown answers by cause: {}", parts.join(", "));
        }
    }
}

fn cmd_check(a: &Args, write_baseline: bool) -> Result<i32, String> {
    let t0 = Instant::now();
    let mut cfg = build_config(a)?;
    cfg.last_run = std::env::var_os("DITTOMARK_SEM_REPEAT").is_none();
    if write_baseline && crate::baseline_import::has_ktlint_baseline(&a.import, &cfg.root) {
        cfg.ktlint_enabled = true;
    }
    let baseline_path = cfg.baseline.clone();
    // The model's check against the build files walks the build: on another thread, while the
    // engine is set up (which walks it too, for lint's options).
    let model = crate::model::read_ahead(&cfg);
    let mut engine = Engine::new(cfg);
    if !engine.config_errors.is_empty() {
        // detekt fails the run on an invalid configuration, before analysing anything.
        for e in &engine.config_errors {
            eprintln!("dittomark: invalid configuration: {e}");
        }
        return Ok(2);
    }
    if engine.needs_types() {
        crate::model::apply_read(&mut engine.cfg, model);
    } else if engine.needs_model() {
        crate::model::apply_model_only(&mut engine.cfg, model);
    }
    let t1 = Instant::now();
    let mut run = engine.run();
    let t2 = Instant::now();
    if a.stats {
        print_stats(&run, &engine, t1 - t0, t2 - t0);
    }
    for w in &engine.cfg.warnings {
        eprintln!("dittomark: warning: {w}");
    }
    // The deep tier: findings the real tools made elsewhere join the same baseline and gate.
    let native = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
    let root = engine.cfg.root.clone();
    for (paths, origin) in [(&engine.cfg.import_detekt, Origin::Detekt), (&engine.cfg.import_lint, Origin::Lint)] {
        for p in paths.iter().filter(|p| p.is_file()) {
            let found = if origin == Origin::Detekt { oracle::read_detekt(p, &root)? } else { oracle::read_lint(p, &root, Some(""))? };
            let n = crate::import::merge(&mut run, &root, found, origin, &native);
            if !a.quiet {
                eprintln!("dittomark: {n} findings taken from {}", p.display());
            }
        }
    }
    let active = |o: Origin, id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.origin == o && m.id == id && st.active);
    if write_baseline {
        let path = baseline_path.ok_or("no baseline file: pass --baseline FILE or set `baseline` in dittomark.toml")?;
        if !a.import.is_empty() {
            let report = crate::baseline_import::import(&run, &root, &a.import, &path, &active)?;
            emit(a, &report.text)?;
            return Ok(0);
        }
        let keep = Baseline::carried(&path, &active);
        let n = Baseline::write_keeping(&run, &path, &keep).map_err(|e| format!("{}: {e}", path.display()))?;
        if !a.quiet {
            eprintln!("dittomark: wrote {} findings to {}", n, path.display());
        }
        return Ok(0);
    }
    let (fresh, stale): (Vec<usize>, usize) = match &baseline_path {
        Some(p) if p.exists() => {
            let b = Baseline::load(p)?;
            let (fresh, stale) = b.diff(&run);
            b.diff_pending(&run, &root, &active, fresh, stale)
        }
        _ => ((0..run.findings.len()).collect(), 0),
    };
    let format = if a.format == Format::Text && a.output.is_none() && std::env::var_os("GITHUB_ACTIONS").is_some() {
        Format::Github
    } else {
        a.format
    };
    emit(a, &report::render(&run, Some(&fresh), format))?;
    // An error fails the run, except one lint was told not to abort on (`abortOnError = false`).
    let errors = crate::lintopts::failing(&run, &engine.cfg, &fresh);
    if !a.quiet {
        let held = run.findings.len() - fresh.len();
        eprintln!(
            "dittomark: {} new finding{} ({} error{}), {} in the baseline{}",
            fresh.len(),
            if fresh.len() == 1 { "" } else { "s" },
            errors,
            if errors == 1 { "" } else { "s" },
            held,
            if stale > 0 { format!(", {stale} baseline entries no longer found (run `dittomark baseline` to drop them)") } else { String::new() },
        );
    }
    if errors > 0 || (a.strict && stale > 0) {
        return Ok(1);
    }
    Ok(0)
}

fn cmd_rules(a: &Args) -> Result<i32, String> {
    let mut known = crate::rules::detekt::known();
    known.extend(crate::rules::lint::known());
    known.extend(crate::rules::ktlint::known());
    // Rules a crate added (`cli::run_with`) and rules of loaded packs.
    let mut registry = crate::rules::Registry::all();
    for p in &a.rule_packs {
        let pack = crate::custom::load(p)?;
        registry.kt.extend(pack.kt);
        registry.checks.extend(pack.checks);
    }
    for p in &a.plugins {
        registry.checks.push(Box::new(crate::plugin::load(p)?));
    }
    for m in registry.metas() {
        if !known.iter().any(|(k, _)| k.id == m.id && k.set == m.set) {
            known.push((m, true));
        }
    }
    let origin = |o: Origin| match o {
        Origin::Detekt => "detekt",
        Origin::Lint => "lint",
        Origin::Custom => "custom",
        Origin::Ktlint => "ktlint",
    };
    let mut out = String::new();
    if a.unported {
        // Every known rule dittomark does not run natively, with the reason where the port gives one.
        let reasons = crate::rules::lint::unported();
        let mut n = 0;
        for (m, imp) in &known {
            if *imp {
                continue;
            }
            n += 1;
            out.push_str(&format!("{:<8} {:<16} {}\n", origin(m.origin), m.set, m.id));
        }
        for (id, reason) in &reasons {
            n += 1;
            out.push_str(&format!("{:<8} {:<16} {:<44} {}\n", "lint", "", id, reason));
        }
        for (o, set, id, _, reason) in crate::rules::inventory::NOT_PORTED {
            n += 1;
            out.push_str(&format!("{:<8} {:<16} {:<44} {}\n", origin(*o), set, id, reason));
        }
        out.push_str(&format!("{n} rules not run natively (import the original tool's report for them: [import] in dittomark.toml)\n"));
        print!("{out}");
        return Ok(0);
    }
    let implemented = known.iter().filter(|(_, i)| *i).count();
    for (m, imp) in &known {
        out.push_str(&format!(
            "{:<8} {:<16} {:<48} {} {}\n",
            origin(m.origin),
            m.set,
            m.id,
            if *imp { "implemented" } else { "-          " },
            if m.default_active { "on by default" } else { "" },
        ));
    }
    out.push_str(&format!("{} rules known, {} implemented\n", known.len(), implemented));
    print!("{out}");
    Ok(0)
}

fn cmd_test_rules(a: &Args) -> Result<i32, String> {
    let mut paths: Vec<PathBuf> = a.rest.iter().map(PathBuf::from).collect();
    if a.root != Path::new(".") {
        paths.insert(0, a.root.clone());
    }
    paths.extend(a.rule_packs.iter().cloned());
    paths.dedup();
    if paths.is_empty() {
        return Err("test-rules needs one or more rule packs".into());
    }
    let mut failed = 0;
    for p in &paths {
        let pack = crate::custom::load(p)?;
        let examples: usize = pack.tests.iter().map(|(_, t)| t.matching.len() + t.not_matching.len()).sum();
        let failures = crate::custom::run_tests(&pack);
        println!("{}: {} rules, {} examples, {} failed", p.display(), pack.tests.len(), examples, failures.len());
        for f in &failures {
            println!("  {f}");
        }
        failed += failures.len();
    }
    Ok(if failed == 0 { 0 } else { 1 })
}

fn cmd_parity(a: &Args) -> Result<i32, String> {
    let mut cfg = build_config(a)?;
    if a.custom {
        // The rules of this run that dittomark does not have built in, by id.
        let builtin: std::collections::HashSet<&str> = crate::rules::Registry::builtin().metas().iter().map(|m| m.id).collect();
        let probe = Engine::new(cfg);
        // Each compared with the report of its kind: lint issues with lint's report, the rest
        // (detekt-style rules, packs, plugins' rules) with detekt's; those the run has on.
        let compared = |o: Origin| match o {
            Origin::Lint => !a.lint_reports.is_empty(),
            Origin::Custom | Origin::Detekt => a.detekt_report.is_some(),
            Origin::Ktlint => a.ktlint_report.is_some(),
        };
        let custom: Vec<String> = probe
            .metas
            .iter()
            .zip(&probe.states)
            .filter(|(m, st)| st.active && !builtin.contains(m.id) && compared(m.origin))
            .map(|(m, _)| m.id.to_string())
            .filter(|id| a.only.is_empty() || a.only.contains(id))
            .collect();
        drop(probe);
        if custom.is_empty() {
            return Err("parity --custom: no rules of your own in this run (give --rules, --plugin, or run the dittomark your rule crate builds)".into());
        }
        cfg = build_config(a)?;
        cfg.only = custom;
    }
    // Compare only the rules of the tool whose report is given.
    if a.detekt_report.is_none() {
        cfg.detekt_enabled = false;
    }
    if a.lint_reports.is_empty() {
        cfg.lint_enabled = false;
    }
    if a.ktlint_report.is_none() {
        cfg.ktlint_enabled = false;
    }
    let root = cfg.root.clone();
    let mut engine = Engine::new(cfg);
    for e in &engine.config_errors {
        eprintln!("dittomark: invalid configuration: {e}");
    }
    if engine.needs_types() {
        crate::model::apply(&mut engine.cfg);
    } else if engine.needs_model() {
        crate::model::apply_model_only(&mut engine.cfg, None);
    }
    for w in &engine.cfg.warnings {
        eprintln!("dittomark: warning: {w}");
    }
    let run = engine.run();
    let mut expected = Vec::new();
    if let Some(p) = &a.detekt_report {
        expected.extend(oracle::read_detekt(p, &root)?);
    }
    for p in &a.lint_reports {
        expected.extend(oracle::read_lint(p, &root, a.lint_base.as_deref())?);
    }
    if let Some(p) = &a.ktlint_report {
        expected.extend(oracle::read_ktlint(p, &root)?);
    }
    oracle::place_by_text(&mut expected, &run, &root);
    let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
    let table = oracle::compare(&run, &expected, &active, a.all);
    let mut out = String::new();
    out.push_str(&format!("{:<44} {:>8} {:>8} {:>8} {:>8} {:>8}\n", "rule", "both", "missed", "extra", "col ok", "msg ok"));
    let (mut both, mut missed, mut extra) = (0u32, 0u32, 0u32);
    let mut exact = 0;
    let mut compared = 0;
    for (rule, p) in &table {
        let implemented = active(rule);
        if implemented {
            both += p.both;
            missed += p.missed;
            extra += p.extra;
            compared += 1;
            if p.exact() {
                exact += 1;
            }
        }
        out.push_str(&format!(
            "{:<44} {:>8} {:>8} {:>8} {:>8} {:>8}  {}\n",
            rule,
            p.both,
            p.missed,
            p.extra,
            p.same_col,
            p.same_msg,
            if !implemented {
                "not implemented"
            } else if p.exact() {
                "exact"
            } else if p.missed == 0 && p.extra == 0 {
                // Every finding found, but some at another column, with another message or at
                // another severity.
                if p.same_sev != p.both && p.same_col == p.both && p.same_msg == p.both { "DIFFERS (severity)" } else { "DIFFERS (col/msg)" }
            } else {
                "DIFFERS"
            }
        ));
        if a.examples {
            for e in &p.sev_examples {
                out.push_str(&format!("    severity  {e}\n"));
            }
            for e in &p.missed_examples {
                out.push_str(&format!("    missed  {e}\n"));
            }
            for e in &p.extra_examples {
                out.push_str(&format!("    extra   {e}\n"));
            }
            for e in &p.msg_examples {
                out.push_str(&format!("    message {e}\n"));
            }
        }
    }
    out.push_str(&format!(
        "\n{} rules compared, {} exact. Findings: {} matched, {} missed, {} extra ({:.2}% of the other tool's findings reproduced)\n",
        compared,
        exact,
        both,
        missed,
        extra,
        if both + missed > 0 { 100.0 * both as f64 / (both + missed) as f64 } else { 100.0 }
    ));
    emit(a, &out)?;
    Ok(if missed + extra == 0 { 0 } else { 1 })
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        let name = name.to_string_lossy();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            if name == "build" || name.starts_with('.') || name == "node_modules" {
                continue;
            }
            walk(&p, out);
        } else if name.ends_with(".kt") || name.ends_with(".kts") {
            out.push(p);
        }
    }
}

fn dump(f: &KtFile, n: u32, depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
    let t = f.text_str(n);
    let short: String = t.chars().take(60).map(|c| if c == '\n' { ' ' } else { c }).collect();
    let (line, col) = f.lexed.line_col(f.src, f.span(n).0);
    out.push_str(&format!("{:?} {}:{} {:?}\n", f.tree.k(n), line, col, short));
    for c in f.tree.children(n) {
        dump(f, c, depth + 1, out);
    }
}

fn cmd_dump(a: &Args) -> Result<i32, String> {
    let path = a.rest.first().ok_or("dump needs a file")?;
    let src = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let mut src = src;
    crate::engine::normalize_line_ends(&mut src);
    let mut ws = KtWorkspace::default();
    if path.ends_with(".kts") {
        ws.parse_script(&src);
    } else {
        ws.parse(&src);
    }
    let mut f = KtFile::new(path, &src, &ws.lexed, &ws.tree);
    f.script = ws.script;
    let mut out = String::new();
    if a.psi {
        out = crate::rules::ktlint::psi_ast::dump(&f);
    } else if a.leaves {
        out = crate::kotlin::leaves::dump(&f);
    } else {
        dump(&f, 0, 0, &mut out);
    }
    print!("{out}");
    eprintln!("syntax errors: {}", ws.syntax_errors);
    Ok(0)
}

fn cmd_parse_check(a: &Args) -> Result<i32, String> {
    let t0 = Instant::now();
    let mut files = Vec::new();
    for p in &a.rest {
        let p = Path::new(p);
        if p.is_dir() {
            walk(p, &mut files);
        } else {
            files.push(p.to_path_buf());
        }
    }
    files.sort();
    let t1 = Instant::now();
    let mut ws = KtWorkspace::default();
    let (mut bytes, mut toks, mut nodes, mut bad, mut errs) = (0usize, 0usize, 0usize, 0u32, 0u32);
    let zero = std::time::Duration::ZERO;
    let (mut d_read, mut d_lex, mut d_parse, mut d_build) = (zero, zero, zero, zero);
    for p in &files {
        let t = Instant::now();
        let Ok(src) = std::fs::read(p) else { continue };
        let t_read = Instant::now();
        crate::kotlin::lex(&src, &mut ws.lexed);
        let t_lex = Instant::now();
        ws.syntax_errors = crate::kotlin::parser::parse(&ws.lexed.toks, &mut ws.pnodes);
        let t_parse = Instant::now();
        ws.tree.build(&ws.pnodes);
        let t_build = Instant::now();
        d_read += t_read - t;
        d_lex += t_lex - t_read;
        d_parse += t_parse - t_lex;
        d_build += t_build - t_parse;
        bytes += src.len();
        toks += ws.lexed.toks.len();
        nodes += ws.tree.len() as usize;
        if ws.syntax_errors > 0 {
            bad += 1;
            errs += ws.syntax_errors;
            if bad <= 60 {
                let f = KtFile::new("", &src, &ws.lexed, &ws.tree);
                let first = (0..ws.tree.len()).find(|&n| ws.tree.k(n) == K::Error).unwrap();
                let (off, _) = f.span(first);
                let (line, col) = ws.lexed.line_col(&src, off);
                let ls = ws.lexed.line_starts[(line - 1) as usize] as usize;
                let le = src[ls..].iter().position(|&b| b == b'\n').map(|x| ls + x).unwrap_or(src.len());
                println!("{}:{}:{}: {} errors\n    {}", p.display(), line, col, ws.syntax_errors, String::from_utf8_lossy(&src[ls..le]).trim());
            }
        }
    }
    let t2 = Instant::now();
    println!("read {d_read:?}, lex {d_lex:?}, parse {d_parse:?}, build {d_build:?}");
    println!(
        "{} files, {} bytes, {} tokens, {} nodes; {} files with errors ({} errors); walk {:?}, read+parse {:?} ({:.0} MB/s)",
        files.len(),
        bytes,
        toks,
        nodes,
        bad,
        errs,
        t1 - t0,
        t2 - t1,
        bytes as f64 / 1e6 / (t2 - t1).as_secs_f64()
    );
    Ok(if bad > 0 { 1 } else { 0 })
}

fn collect_kt_files(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        if matches!(path.extension().and_then(|e| e.to_str()), Some("kt" | "kts")) {
            out.push(path.to_path_buf());
        }
        return;
    }
    let Ok(rd) = std::fs::read_dir(path) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || matches!(name, "build" | "target" | "node_modules") {
                continue;
            }
        }
        collect_kt_files(&p, out);
    }
}

fn cmd_fix(a: &Args) -> Result<i32, String> {
    let t0 = Instant::now();
    let targets: Vec<PathBuf> = if a.rest.is_empty() {
        vec![a.root.clone()]
    } else {
        a.rest.iter().map(PathBuf::from).collect()
    };
    let mut files = Vec::new();
    for t in &targets {
        let canon = t.canonicalize().map_err(|e| format!("{}: {e}", t.display()))?;
        collect_kt_files(&canon, &mut files);
    }
    let root = a.root.canonicalize().unwrap_or_else(|_| a.root.clone());
    let ec_root = if root.is_dir() { root.clone() } else { root.parent().unwrap_or(&root).to_path_buf() };
    let ec = crate::editorconfig::EditorConfigs::default();

    let mut changed = 0usize;
    let mut total_edits = 0usize;
    for path in &files {
        let Ok(src) = std::fs::read_to_string(path) else { continue };
        let props = ec.props_for(path);
        let rel = path.strip_prefix(&ec_root).unwrap_or(path).to_string_lossy();
        let res = crate::rules::ktlint::fix::fix_source(&rel, &src, &props, &a.only);
        if res.changed {
            changed += 1;
            total_edits += res.edits_applied;
            if a.dry_run {
                if !a.quiet {
                    println!("would fix: {}", path.display());
                }
            } else {
                std::fs::write(path, res.output.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
                if !a.quiet {
                    println!("fixed: {} ({} edits)", path.display(), res.edits_applied);
                }
            }
        }
    }
    if a.stats && !a.quiet {
        eprintln!(
            "dittomark fix: {} files scanned, {} {} ({} edits) in {:.1} ms",
            files.len(),
            changed,
            if a.dry_run { "would change" } else { "changed" },
            total_edits,
            t0.elapsed().as_secs_f64() * 1e3
        );
    }
    Ok(if a.dry_run && changed > 0 { 1 } else { 0 })
}

/// Run the `dittomark` command with these arguments (the program name first, as `std::env::args`
/// gives them), and return its exit code.
pub fn run(argv: Vec<String>) -> i32 {
    let args: Vec<String> = argv.into_iter().skip(1).collect();
    let Some(cmd) = args.first().cloned() else {
        eprint!("{USAGE}");
        return 2;
    };
    // `model` has options of its own, and passes the rest to Gradle.
    if cmd == "model" {
        return match crate::model::gradle::command(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("dittomark: {e}");
                2
            }
        };
    }
    let parsed = match parse_args(&args[1..]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("dittomark: {e}");
            return 2;
        }
    };
    let result = match cmd.as_str() {
        "check" => cmd_check(&parsed, false),
        "fix" => cmd_fix(&parsed),
        "baseline" => cmd_check(&parsed, true),
        "rules" => cmd_rules(&parsed),
        "parity" => cmd_parity(&parsed),
        "dump" => cmd_dump(&parsed),
        "parse-check" => cmd_parse_check(&parsed),
        "test-rules" => cmd_test_rules(&parsed),
        "help" | "--help" | "-h" => {
            print!("{USAGE}");
            Ok(0)
        }
        other => Err(format!("unknown command `{other}`; try `dittomark help`")),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("dittomark: {e}");
            2
        }
    }
}

/// Run the `dittomark` command with rules of your own added to the built-in ones: `extend` is
/// called with the registry every time dittomark builds one, and adds to it
/// (`registry.kt.push(Box::new(MyRule::default()))`, `registry.checks.push(…)`). Your rules then
/// run in the same pass as dittomark's own, with the same configuration, suppression, baseline and
/// reports. See docs/CUSTOM-RULES.md.
pub fn run_with(argv: Vec<String>, extend: impl Fn(&mut crate::rules::Registry) + Send + Sync + 'static) -> i32 {
    crate::rules::extend_registry(extend);
    run(argv)
}
