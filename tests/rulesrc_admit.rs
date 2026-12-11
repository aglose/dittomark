//! Admission of real rule modules (P-lower): the committed `expected-admission.txt` of each
//! vendored module, the language fixtures (one per refusal kind and per subset gotcha), and the
//! corpus partition (`#[ignore]`: `GL_CORPUS=~/scratch/detekt-custom-corpus cargo test --test
//! rulesrc_admit -- --ignored`).
//!
//! `GL_BLESS=1` rewrites the goldens.

use greenlight::rulesrc::admit::{AssumeRows, Rows, TableRows};
use greenlight::rulesrc::allow::Table;
use greenlight::rulesrc::load::{load_with, Loaded};
use greenlight::rulesrc::Admission;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rulesrc")
}

/// One line per provider and rule: `module set > id: admitted` or the refusal.
fn render(l: &Loaded) -> String {
    let mut out = String::new();
    for (m, module) in l.inventory.modules.iter().enumerate() {
        for (s, set) in module.rule_sets.iter().enumerate() {
            let sl = &l.modules[m].sets[s];
            let shown = |a: &Admission| match a {
                Admission::Admitted => "admitted".to_string(),
                Admission::Refused(r) => format!("refused {}", r.message()),
            };
            out.push_str(&format!("{} {} provider {}: {}\n", module.dir, set.shown_id(), set.provider, shown(&sl.provider)));
            for (r, rule) in set.rules.iter().enumerate() {
                let rl = &sl.rules[r];
                out.push_str(&format!("{} {} > {}: {}\n", module.dir, set.shown_id(), rule.shown_id(), shown(&rl.admission)));
            }
        }
    }
    out
}

/// The lowered program of each module.
fn ir(l: &Loaded) -> String {
    l.modules.iter().map(|m| greenlight::rulesrc::lower::render(&m.lowered.program)).collect::<Vec<_>>().join("\n")
}

fn check(golden: &Path, got: &str) {
    if std::env::var_os("GL_BLESS").is_some() {
        std::fs::create_dir_all(golden.parent().unwrap()).unwrap();
        std::fs::write(golden, got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(golden).unwrap_or_default();
    assert_eq!(got, want, "{} (GL_BLESS=1 rewrites it)", golden.display());
}

fn load(root: &Path, dirs: &[&str], rows: &dyn Rows) -> Loaded {
    let dirs: Vec<String> = dirs.iter().map(|d| d.to_string()).collect();
    load_with(root, &dirs, rows)
}

/// The vendored modules, against this branch's table and against the language-only view.
#[test]
fn real_rule_modules_are_admitted_as_committed() {
    for (name, module) in [("detekt-custom-rule-template", "."), ("aws-toolkit-jetbrains", "detekt-rules")] {
        let dir = base().join(name);
        let golden = base().join("admit").join(name);
        let l = load(&dir, &[module], &TableRows(Table::global()));
        check(&golden.join("expected-admission.txt"), &render(&l));
        let l = load(&dir, &[module], &AssumeRows);
        check(&golden.join("expected-admission-language.txt"), &render(&l));
        check(&golden.join("expected-ir-language.txt"), &ir(&l));
    }
}

/// Each module under `lang/`: its admission with the language-only view (what lowering and
/// admission themselves decide).
#[test]
fn language_fixtures_are_admitted_as_committed() {
    let lang = base().join("lang");
    let mut names: Vec<String> = std::fs::read_dir(&lang).unwrap().filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert!(!names.is_empty());
    for name in names {
        let dir = lang.join(&name);
        // `MODULES`: the module directories of a fixture of several (default: the fixture itself).
        let modules = std::fs::read_to_string(dir.join("MODULES")).unwrap_or_else(|_| ".".into());
        let modules: Vec<&str> = modules.split_whitespace().collect();
        let l = load(&dir, &modules, &AssumeRows);
        assert!(l.inventory.rule_count() > 0, "{name}: no rule found");
        check(&dir.join("expected-admission.txt"), &render(&l));
        check(&dir.join("expected-ir.txt"), &ir(&l));
    }
}

// ---------------------------------------------------------------------------------------------
// The corpus partition (gate G2).
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct Tally {
    repos: usize,
    modules: usize,
    rules: usize,
    admitted: usize,
    by_kind: BTreeMap<String, usize>,
    examples: BTreeMap<String, String>,
    by_construct: BTreeMap<String, usize>,
    rows: Vec<String>,
    /// Every refusal, `repo set > rule: message`.
    all: Vec<String>,
}

/// A refusal kind without its detail (`unknown-member:Rule.report` -> `unknown-member`).
fn family(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

fn tally(corpus: &Path, rows: &dyn Rows) -> Tally {
    let mut t = Tally::default();
    let mut repos: Vec<PathBuf> = std::fs::read_dir(corpus).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.join("SOURCE.txt").exists()).collect();
    repos.sort();
    for repo in repos {
        let src = std::fs::read_to_string(repo.join("SOURCE.txt")).unwrap_or_default();
        let dirs: Vec<String> = src.lines().next().unwrap_or("").split('\t').nth(3).unwrap_or("").split_whitespace().map(|s| s.to_string()).collect();
        if dirs.is_empty() {
            continue;
        }
        t.repos += 1;
        let l = load_with(&repo, &dirs, rows);
        let name = repo.file_name().unwrap().to_string_lossy().into_owned();
        let (mut n, mut ok) = (0, 0);
        for (m, module) in l.inventory.modules.iter().enumerate() {
            t.modules += 1;
            for (s, set) in module.rule_sets.iter().enumerate() {
                for r in 0..set.rules.len() {
                    let rl = &l.modules[m].sets[s].rules[r];
                    n += 1;
                    match &rl.admission {
                        Admission::Admitted => ok += 1,
                        Admission::Refused(e) => {
                            let id = e.kind.id();
                            let fam = family(&id).to_string();
                            *t.by_kind.entry(fam.clone()).or_default() += 1;
                            t.examples.entry(fam).or_insert_with(|| format!("{name}: {}", e.message()));
                            t.all.push(format!("{name} {} > {}: {}", set.shown_id(), set.rules[r].shown_id(), e.message()));
                            *t.by_construct.entry(id).or_default() += 1;
                        }
                    }
                }
            }
        }
        t.rules += n;
        t.admitted += ok;
        t.rows.push(format!("| {name} | {} | {n} | {ok} |", l.inventory.modules.len()));
    }
    t
}

fn report(title: &str, t: &Tally) -> String {
    let mut out = format!("## {title}\n\n");
    let pct = if t.rules == 0 { 0.0 } else { 100.0 * t.admitted as f64 / t.rules as f64 };
    out.push_str(&format!("{} repos, {} modules, {} rules: **{} admitted ({pct:.1}%)**, {} refused.\n\n", t.repos, t.modules, t.rules, t.admitted, t.rules - t.admitted));
    out.push_str("Refusals by kind (each rule counted once, by its first blocking construct):\n\n| kind | rules | example |\n|---|---:|---|\n");
    let mut kinds: Vec<(&String, &usize)> = t.by_kind.iter().collect();
    kinds.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (k, n) in kinds {
        let ex = t.examples.get(k).map(|s| s.replace('|', "\\|")).unwrap_or_default();
        out.push_str(&format!("| {k} | {n} | {ex} |\n"));
    }
    out.push_str("\nTop refusal reasons (kind with its detail):\n\n| reason | rules |\n|---|---:|\n");
    let mut cons: Vec<(&String, &usize)> = t.by_construct.iter().collect();
    cons.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (k, n) in cons.into_iter().take(40) {
        out.push_str(&format!("| `{}` | {n} |\n", k.replace('|', "\\|")));
    }
    if std::env::var_os("GL_PARTITION_LIST").is_some() {
        out.push_str("\nEvery refusal:\n\n```\n");
        for a in &t.all {
            out.push_str(a);
            out.push('\n');
        }
        out.push_str("```\n");
    }
    out.push_str("\nBy repo:\n\n| repo | modules | rules | admitted |\n|---|---:|---:|---:|\n");
    for r in &t.rows {
        out.push_str(r);
        out.push('\n');
    }
    out.push('\n');
    out
}

#[test]
#[ignore]
fn corpus_partition() {
    let corpus = std::env::var_os("GL_CORPUS").map(PathBuf::from).unwrap_or_else(|| Path::new(&std::env::var("HOME").unwrap()).join("scratch/detekt-custom-corpus"));
    let real = tally(&corpus, &TableRows(Table::global()));
    let lang = tally(&corpus, &AssumeRows);
    let mut out = String::new();
    out.push_str(&report("With the table as it stands on this branch", &real));
    out.push_str(&report("Language only: every PSI, stdlib and detekt row assumed present and verified", &lang));
    match std::env::var_os("GL_PARTITION_OUT") {
        Some(p) => std::fs::write(p, out).unwrap(),
        None => println!("{out}"),
    }
}
