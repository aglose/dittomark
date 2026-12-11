//! The PSI view of `src/rulesrc/psi` against the real Kotlin compilers (P-psi's acceptance,
//! `docs/RULESRC.md` section 10):
//!
//! - **G1**: `greenlight dump --psi-members` on every `tests/parser/*.kt` that has a
//!   `tests/rulesrc/members/*.members` golden (`tools/rulesrc/members-dump.sh --corpus`, detekt
//!   2.0.0-alpha.7): every structure line equal, every member line greenlight prints equal to the
//!   golden's; coverage (member lines printed / in the golden) is reported. The same for the
//!   real files of `tests/fixtures/rulesrc/walk/real_*/` (`<case>.members`) and, `--api 1`,
//!   for every walk case against detekt 1.23.8's compiler (`<case>.members-1.23.8`).
//! - **Walk**: `tests/fixtures/rulesrc/walk/<case>/<case>.walk` (and `.walk-1.23.8`), written by
//!   `tools/rulesrc/psi-walk.sh --fixtures`: every element of the compiler's tree, leaves
//!   included, with its element type, class and UTF-16 range, then every visitor call of a rule
//!   that overrides every visitor method and calls `super`: the view and its walker must print
//!   the same, line for line.

use greenlight::kotlin::{KtFile, KtWorkspace};
use greenlight::rulesrc::psi::dump;
use greenlight::rulesrc::ApiGen;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_greenlight");

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Parse a file as `greenlight dump` does and run `f` on it.
fn with_file<R>(path: &Path, f: impl FnOnce(&KtFile) -> R) -> R {
    let mut src = std::fs::read(path).unwrap();
    greenlight::engine::normalize_line_ends(&mut src);
    let mut ws = KtWorkspace::default();
    let p = path.to_string_lossy().to_string();
    if p.ends_with(".kts") {
        ws.parse_script(&src);
    } else {
        ws.parse(&src);
    }
    let mut file = KtFile::new(&p, &src, &ws.lexed, &ws.tree);
    file.script = ws.script;
    f(&file)
}

/// The lines of a members dump: structure lines by element, member lines by (element, key).
struct Members {
    header: String,
    structure: Vec<String>,
    members: BTreeMap<(usize, String), String>,
}

fn parse_members(text: &str) -> Members {
    let mut m = Members { header: String::new(), structure: Vec::new(), members: BTreeMap::new() };
    for line in text.lines() {
        if line.starts_with("# ") {
            m.header = line.to_string();
        } else if line.starts_with('#') {
            m.structure.push(line.to_string());
        } else if let Some(rest) = line.strip_prefix("  ") {
            let (k, v) = rest.split_once('=').unwrap();
            m.members.insert((m.structure.len() - 1, k.to_string()), v.to_string());
        }
    }
    m
}

#[derive(Default)]
struct Coverage {
    golden: usize,
    printed: usize,
    by_key: BTreeMap<String, (usize, usize)>,
}

/// Compare greenlight's dump with a golden; return the differences (empty when equal).
fn compare(name: &str, ours: &str, golden: &str, cov: &mut Coverage) -> Vec<String> {
    let (o, g) = (parse_members(ours), parse_members(golden));
    let mut diffs = Vec::new();
    if o.header != g.header {
        diffs.push(format!("{name}: header\n  ours:   {}\n  golden: {}", o.header, g.header));
    }
    for i in 0..o.structure.len().max(g.structure.len()) {
        let (a, b) = (o.structure.get(i), g.structure.get(i));
        if a != b {
            diffs.push(format!("{name}: structure line {i}\n  ours:   {}\n  golden: {}", a.map_or("-", |s| s), b.map_or("-", |s| s)));
        }
    }
    for ((id, k), v) in &g.members {
        let e = cov.by_key.entry(k.clone()).or_default();
        e.0 += 1;
        cov.golden += 1;
        if let Some(ov) = o.members.get(&(*id, k.clone())) {
            e.1 += 1;
            cov.printed += 1;
            if ov != v {
                diffs.push(format!("{name}: #{id} {k}\n  ours:   {ov}\n  golden: {v}"));
            }
        }
    }
    for (id, k) in o.members.keys() {
        if !g.members.contains_key(&(*id, k.clone())) {
            diffs.push(format!("{name}: #{id} {k}: printed, not in the golden"));
        }
    }
    diffs
}

fn dump_members(src: &Path, api: &str) -> String {
    let o = Command::new(BIN).args(["dump", "--psi-members", "--api", api]).arg(src).output().expect("run greenlight");
    assert!(o.status.success(), "dump --psi-members {}: {}", src.display(), String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

fn report(what: &str, diffs: &[String], cov: &Coverage) {
    eprintln!("{what}: {} of {} golden member lines printed ({:.1}%)", cov.printed, cov.golden, 100.0 * cov.printed as f64 / cov.golden.max(1) as f64);
    for (k, (g, p)) in &cov.by_key {
        if p < g {
            eprintln!("  {k}: {p}/{g}");
        }
    }
    if !diffs.is_empty() {
        let shown: Vec<&String> = diffs.iter().take(40).collect();
        panic!("{what}: {} differences\n{}", diffs.len(), shown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    }
}

/// Gate G1: the 19 parser-corpus goldens, detekt 2.x's compiler.
#[test]
fn g1_psi_members_equal_the_compilers_on_the_parser_corpus() {
    let dir = root().join("tests/rulesrc/members");
    let mut goldens: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "members")).collect();
    goldens.sort();
    assert_eq!(goldens.len(), 19, "the G1 corpus");
    let mut diffs = Vec::new();
    let mut cov = Coverage::default();
    for g in &goldens {
        let stem = g.file_stem().unwrap().to_string_lossy().to_string();
        let src = root().join("tests/parser").join(format!("{stem}.kt"));
        let ours = dump_members(&src, "2");
        diffs.extend(compare(&stem, &ours, &std::fs::read_to_string(g).unwrap(), &mut cov));
    }
    report("G1 (2.x)", &diffs, &cov);
}

fn cases() -> Vec<(String, PathBuf)> {
    let dir = root().join("tests/fixtures/rulesrc/walk");
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let d = e.unwrap().path();
        if !d.is_dir() {
            continue;
        }
        let name = d.file_name().unwrap().to_string_lossy().to_string();
        for ext in ["kt", "kts"] {
            let src = d.join(format!("{name}.{ext}"));
            if src.exists() {
                out.push((name.clone(), src));
            }
        }
    }
    out.sort();
    out
}

/// The members goldens of `tests/fixtures/rulesrc/walk` for a suffix: `<case>.members` (2.x, the
/// real files: the parser corpus's are G1's) or `<case>.members-1.23.8` (every case, written
/// by `members-dump.sh --version 1.23.8`; a file the compiler fails on has none).
fn walk_members(suffix: &str, api: &str, what: &str, at_least: usize) {
    let mut diffs = Vec::new();
    let mut cov = Coverage::default();
    let mut n = 0;
    for (name, src) in cases() {
        let g = src.with_file_name(format!("{name}.{suffix}"));
        if !g.exists() {
            continue;
        }
        if api == "1" && V1_SKIPPED.contains(&name.as_str()) {
            continue;
        }
        n += 1;
        let ours = dump_members(&src, api);
        diffs.extend(compare(&format!("{name}.{suffix}"), &ours, &std::fs::read_to_string(&g).unwrap(), &mut cov));
    }
    assert!(n >= at_least, "{what}: {n} goldens");
    report(what, &diffs, &cov);
}

/// The parser corpus and the real files against detekt 1.23.8's compiler.
#[test]
fn psi_members_equal_the_1x_compilers() {
    walk_members("members-1.23.8", "1", "1.x", 22);
}

/// The real files (`real_*`, from the custom-rule corpus, a `.kts` build script among them).
#[test]
fn psi_members_equal_the_compilers_on_real_files() {
    walk_members("members", "2", "real files (2.x)", 7);
}

/// Files the 1.x view does not model (a `$$` string with a `$` in it, a doc comment with a
/// backtick: `psi/doc.rs`): skipped, as files with errors are, instead of typed inexactly.
const V1_SKIPPED: &[&str] = &["strings", "kdoc_forms", "real_banned_imports", "real_none_match", "real_public_constructor"];

/// The walk goldens: element types, classes, ranges and the visitor calls, both compilers.
#[test]
fn the_view_and_its_walk_equal_the_compilers() {
    let mut diffs = Vec::new();
    let mut n = 0;
    for (name, src) in cases() {
        for (suffix, gen) in [("walk", ApiGen::V2), ("walk-1.23.8", ApiGen::V1)] {
            let g = src.with_file_name(format!("{name}.{suffix}"));
            let Ok(golden) = std::fs::read_to_string(&g) else { continue };
            n += 1;
            let ours = with_file(&src, |f| dump::walk(f, gen));
            let ours = match ours {
                Ok(o) => o,
                Err(e) => {
                    // Skipped where the compiler fails too, or where 1.x is not modelled.
                    let compiler_fails = golden.lines().next().is_some_and(|h| h.ends_with(" errors=true"));
                    if compiler_fails || (gen == ApiGen::V1 && V1_SKIPPED.contains(&name.as_str())) {
                        continue;
                    }
                    diffs.push(format!("{name}.{suffix}: {e}"));
                    continue;
                }
            };
            let (o, g): (Vec<&str>, Vec<&str>) = (ours.lines().collect(), golden.lines().collect());
            let mut shown = 0;
            for i in 0..o.len().max(g.len()) {
                let (a, b) = (o.get(i), g.get(i));
                if a != b && shown < 6 {
                    shown += 1;
                    diffs.push(format!("{name}.{suffix}:{}\n  ours:   {}\n  golden: {}", i + 1, a.unwrap_or(&"-"), b.unwrap_or(&"-")));
                }
            }
            if std::env::var_os("RULESRC_PSI_OUT").is_some() && ours != golden {
                let out = root().join("target/rulesrc/psi-ours");
                std::fs::create_dir_all(&out).unwrap();
                std::fs::write(out.join(format!("{name}.{suffix}")), &ours).unwrap();
            }
        }
    }
    assert!(n >= 40, "{n} walk goldens");
    assert!(diffs.is_empty(), "{} differences\n{}", diffs.len(), diffs.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// detekt 1.23.8's CLI gives the compiler a file's text with its byte order mark in it (the file
/// has no package: baseline signature `.Bom.kt`); 2.x strips it. The 1.x view does not model that:
/// the file is skipped, as one with errors is.
#[test]
fn psi_view_of_a_1x_file_with_a_bom_is_skipped() {
    let dir = std::env::temp_dir().join(format!("greenlight-bom-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Bom.kt");
    std::fs::write(&path, b"\xEF\xBB\xBFpackage a.b\n\nclass K\n").unwrap();
    let v2 = with_file(&path, |f| dump::walk(f, ApiGen::V2));
    let v1 = with_file(&path, |f| dump::walk(f, ApiGen::V1));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(v2.is_ok(), "{v2:?}");
    assert!(v1.is_err_and(|e| e.contains("source rules skip it")));
}

/// `context(name: Type)` is Kotlin 2.2's syntax: detekt 1.23.8's compiler (2.0) signs a function
/// with one without its context list, so the 1.x view skips the file (2.x models it).
#[test]
fn psi_view_of_a_1x_file_with_context_parameters_is_skipped() {
    let dir = std::env::temp_dir().join(format!("greenlight-ctx-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Ctx.kt");
    std::fs::write(&path, b"context(scope: String) suspend fun f() {}\n").unwrap();
    let v2 = with_file(&path, |f| dump::walk(f, ApiGen::V2));
    let v1 = with_file(&path, |f| dump::walk(f, ApiGen::V1));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(v2.is_ok(), "{v2:?}");
    assert!(v1.is_err_and(|e| e.contains("source rules skip it")));
}
