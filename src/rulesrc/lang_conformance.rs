//! The language subset through the real pipeline: each conformance program
//! `tests/rulesrc/conformance/lang/<case>.kt` (outputs written once by the real Kotlin runtime,
//! `gen.sh` beside them) is read as a rule module is (`index::ModuleIndex`), lowered by
//! `lower::lower_with` against the global table, evaluated from its `main` by `eval::Interp`, and
//! what it prints is compared with the committed `<case>.out` line by line. `eval_conformance.rs`
//! runs the same programs from hand-built IR; this is what proves `admit::LANGUAGE`'s rows
//! (`language_rows_are_verified_by_the_conformance_programs`).
//!
//! The table is the global one with test rows added: `println` (refused in rules, `io-env`)
//! appends to a buffer. `stops.kt`'s harness function `report` uses `try` / `catch`, which the
//! subset refuses; it is replaced here by a row that runs the function and prints the name of
//! the exception the evaluator stopped with: the functions under test are lowered unchanged.
//! `stops.kt` throws `IllegalStateException("boom")`, whose constructor has no row in the global
//! table (so no rule reaches a `throw` today): a test constructor row makes one, so that the
//! `throw` construct itself runs through the real lowering and is proven.

use super::admit::{TableRows, LANGUAGE};
use super::allow::{Args, Arity, BuiltinClass, Evidence, Gens, Host, MemberKind, Owner, Row, RowStatus, Source, Table};
use super::eval::Interp;
use super::index::ModuleIndex;
use super::ir::{Body, ClassRef, FunKind, Program};
use super::lower;
use super::spec::{ApiGen, StopKind};
use super::value::{KStr, ThrowableVal, Unwind, Value};
use std::cell::RefCell;
use std::path::Path;
use std::sync::OnceLock;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn print_line(s: &str) {
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        o.push_str(s);
        o.push('\n');
    });
}

fn println(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let s = match a.get(0) {
        Some(v) => h.to_kstring(v)?.to_string_lossy(),
        None => String::new(),
    };
    print_line(&s);
    Ok(Value::Unit)
}

/// `stops.kt`'s `report(f)`: the exception's simple name, or "no exception".
fn report(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    match h.invoke(&a.arg(0), &[]) {
        Ok(_) => print_line("no exception"),
        Err(Unwind::Stop(s)) => match s.kind {
            StopKind::Exception(name) => print_line(name),
            _ => print_line(&format!("not an exception: {}", s.message())),
        },
        Err(u) => return Err(u),
    }
    Ok(Value::Unit)
}

/// `stops.kt`'s `IllegalStateException(message)` (the only exception it constructs).
fn illegal_state(_: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let message: Option<KStr> = match a.get(0) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    };
    Ok(Value::Host(std::rc::Rc::new(ThrowableVal { name: "IllegalStateException", message })))
}

fn test_row(name: &'static str, arity: Arity, f: super::allow::BuiltinFn) -> Row {
    Row { source: Source::Stdlib, owner: Owner::TopLevel("kotlin.io"), name, kind: MemberKind::Function, arity, params: &[], extension: false, import: None, gens: Gens::Both, status: RowStatus::Verified, evidence: Evidence::Conformance, inline: false, f, data: 0, doc: "test row", implicit: None }
}

/// The global table, `println` printing to the test's buffer, and `reportStop`.
fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table::new();
        for r in Table::global().rows() {
            if r.name != "println" {
                t.add(r.clone());
            }
        }
        t.add(test_row("println", Arity::range(0, 1), println));
        t.add(test_row("reportStop", Arity::exactly(1), report));
        let ise = test_row("IllegalStateException", Arity::range(0, 1), illegal_state);
        t.add(Row { owner: Owner::Class(ClassRef::Builtin(BuiltinClass::Throwable)), kind: MemberKind::Constructor, ..ise });
        t
    })
}

fn dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/rulesrc/conformance/lang")
}

/// The program's source as the test lowers it (`stops.kt`'s harness replaced).
fn source(case: &str) -> String {
    let text = std::fs::read_to_string(dir().join(format!("{case}.kt"))).unwrap();
    if !case.starts_with("stops") {
        return text;
    }
    let start = text.find("fun report(").expect("stops.kt: report");
    let end = start + text[start..].find("\n}\n").expect("stops.kt: end of report") + 3;
    format!("{}fun report(f: () -> Any?) = reportStop(f)\n{}", &text[..start], &text[end..])
}

fn lower_case(case: &str) -> Program {
    let mut problems = Vec::new();
    let idx = ModuleIndex::from_sources(vec![(format!("src/main/kotlin/{case}.kt"), source(case).into_bytes())], &mut problems);
    assert!(problems.is_empty(), "{case}: {problems:?}");
    lower::lower_with(Some(ApiGen::V2), &idx, &TableRows(table())).program
}

/// Run `main` of a lowered case: what it printed, or why not.
fn run(p: &Program) -> Result<String, String> {
    let main = p.funs.iter().position(|f| f.kind == FunKind::TopLevel && p.sym(f.name) == "main").ok_or("no main")? as u32;
    OUT.with(|o| o.borrow_mut().clear());
    let mut i = Interp::new(p, ApiGen::V2, None).with_table(table());
    let r = i.call_fun(main, [None, None], &[]);
    let out = OUT.with(|o| std::mem::take(&mut *o.borrow_mut()));
    match r {
        Ok(_) => Ok(out),
        Err(u) => Err(format!("stopped: {}\nprinted so far:\n{out}", Interp::into_stop(u).message())),
    }
}

const CASES: &[&str] = &["basics", "classes", "classes_subset", "collections", "control", "declarations", "equality", "equality_subset", "functions", "functions_subset", "named_args", "nullsafety", "stops", "stops_subset"];

/// The programs that use a construct outside the subset: lowering refuses it at its place (so a
/// rule using it is refused, never run), and the program, whose `main` reaches it, is not run.
/// Each refusal is listed exactly. `<case>_subset.kt` is the same program without that construct,
/// its output written by the real runtime too (`gen.sh`), and it runs.
const OUTSIDE: &[(&str, &[&str])] = &[
    // State of an `object` changed: shared across files, refused on purpose.
    ("classes", &["next: `count++` (shared-state) at src/main/kotlin/classes.kt:67:9"]),
    // A string holding a lone surrogate: the IR's strings are UTF-8.
    ("equality", &["main: `\\uDE00` (syntax:string escape) at src/main/kotlin/equality.kt:54:30"]),
    // An anonymous function (`fun(x: Int): Int { … }`) is not lowered.
    ("functions", &["main: `fun(x: Int): Int { return x * x }` (syntax:anonymous function) at src/main/kotlin/functions.kt:81:14"]),
];

fn refusals(p: &Program) -> Vec<String> {
    p.funs
        .iter()
        .filter_map(|f| match f.body {
            Body::Refused(id) => Some(format!("{}: {}", p.sym(f.name), p.refusals[id as usize].message())),
            _ => None,
        })
        .collect()
}

fn check(case: &str) -> Result<(), String> {
    let p = lower_case(case);
    let refused = refusals(&p);
    if let Some((_, want)) = OUTSIDE.iter().find(|(c, _)| *c == case) {
        return if refused == *want { Ok(()) } else { Err(format!("refusals {refused:?}, want {want:?}")) };
    }
    if !refused.is_empty() {
        return Err(format!("lowering refused: {refused:?}"));
    }
    let got = run(&p)?;
    let want = std::fs::read_to_string(dir().join(format!("{case}.out"))).unwrap();
    let (g, w): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    for (i, (a, b)) in g.iter().zip(&w).enumerate() {
        if a != b {
            return Err(format!("{case}.out line {}: got {a:?}, the JVM printed {b:?}", i + 1));
        }
    }
    if g.len() != w.len() {
        return Err(format!("{case}: {} lines printed, the JVM printed {}", g.len(), w.len()));
    }
    Ok(())
}

#[test]
fn the_conformance_programs_lowered_print_what_the_jvm_printed() {
    let failures: Vec<String> = CASES.iter().filter_map(|c| check(c).err().map(|e| format!("{c}: {e}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_conformance_program_is_tested() {
    let mut on_disk: Vec<String> = std::fs::read_dir(dir()).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".kt").map(str::to_string)).collect();
    on_disk.sort();
    assert_eq!(on_disk, CASES);
}

/// Each `LANGUAGE` row is `Verified` (evidence `Conformance`) only because the programs above
/// run it through the real lowering and the evaluator and print what the JVM printed.
#[test]
fn language_rows_are_verified_by_the_conformance_programs() {
    for r in LANGUAGE {
        assert_eq!(r.status == RowStatus::Verified, r.evidence == Evidence::Conformance, "{}", r.construct);
    }
}
