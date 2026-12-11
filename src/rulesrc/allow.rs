//! The allow-list: everything a rule's source may use and still be admitted.
//!
//! **Frozen interface (WP01); every table is empty in v0.2.4**, so no rule is admitted and
//! none runs. A table gains a row together with its evidence, one verified row at a time (WP06
//! for PSI members, WP08 for the language subset, WP10 for the stdlib, WP11 for the detekt API).
//!
//! One set of tables serves three readers, so they cannot disagree:
//!
//! - the **loader** admits a rule only if every construct, call and member in everything the
//!   rule reaches has a row; the first one without is the refusal it reports;
//! - the **evaluator** calls the row's function;
//! - **`greenlight rules --source-subset`** prints the tables.
//!
//! A row that turns out wrong is removed, never patched around: the rules that needed it go
//! back to being refused (a miss), instead of running inexactly.

use super::eval::{Host, Stop};
use super::psi::PsiNode;
use super::spec::ApiGen;
use super::value::Value;

/// What proves a row. A row is added with its evidence or not at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Evidence {
    /// The real compiler's value of the member on every element of the parser corpus
    /// (`tests/rulesrc/members/*.members`, `tools/rulesrc/members-dump.sh`).
    MemberDump,
    /// A probe rule run by real detekt (`tools/rulesrc/probe`, `PROBE-FINDINGS.md`).
    Probe,
    /// Outputs written once by the real Kotlin runtime (evaluator conformance).
    Conformance,
}

/// A property (no arguments) or a function with a number of arguments; `lambda`: the last
/// argument may be a trailing lambda.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Property,
    Function { params: u8, lambda: bool },
}

/// A construct of the language subset: what the lowering accepts, by the syntax kinds it is
/// written with.
pub struct LangRow {
    /// As `--source-subset` prints it: `if / else`, `when with subject`, `string template`.
    pub construct: &'static str,
    pub kinds: &'static [crate::kotlin::K],
    pub evidence: Evidence,
}

/// A member of a PSI class, or a `psiUtil` / detekt-psi-utils extension on one.
pub struct PsiMemberRow {
    /// The PSI class or interface that declares it (it holds for the subclasses), by simple name.
    pub owner: &'static str,
    pub name: &'static str,
    pub shape: Shape,
    /// 1: verified on the member dump for every element of the corpus. Higher tiers are not
    /// admitted until they are tier 1.
    pub tier: u8,
    /// The generations it is verified for.
    pub gens: &'static [ApiGen],
    pub evidence: Evidence,
    pub eval: fn(host: &mut dyn Host, receiver: PsiNode, args: &[Value]) -> Result<Value, Stop>,
}

/// A member of a stdlib type (`String.substringAfterLast`, `List.any`), or a top-level stdlib
/// function (`listOf`; then `receiver` is empty).
pub struct StdRow {
    /// The receiver's kind as `Value::kind` names it, or `""`.
    pub receiver: &'static str,
    pub name: &'static str,
    pub shape: Shape,
    pub evidence: Evidence,
    pub eval: fn(host: &mut dyn Host, receiver: Option<&Value>, args: &[Value]) -> Result<Value, Stop>,
}

/// A piece of the detekt API a rule body may use (`report`, `Entity.from`, `Finding`,
/// `CodeSmell`, `config`).
pub struct ApiRow {
    pub gen: ApiGen,
    /// As written in rule sources: `Entity.from`, `report`, `valueOrDefault`.
    pub name: &'static str,
    pub shape: Shape,
    pub evidence: Evidence,
    pub eval: fn(host: &mut dyn Host, receiver: Option<&Value>, args: &[Value]) -> Result<Value, Stop>,
}

/// The language subset. Empty in v0.2.4.
pub static LANGUAGE: &[LangRow] = &[];
/// PSI members. Empty in v0.2.4.
pub static PSI_MEMBERS: &[PsiMemberRow] = &[];
/// The stdlib. Empty in v0.2.4.
pub static STDLIB: &[StdRow] = &[];
/// The detekt API. Empty in v0.2.4.
pub static DETEKT_API: &[ApiRow] = &[];

/// One table's name and size, for `--source-subset`.
pub struct TableSummary {
    pub name: &'static str,
    pub rows: usize,
}

/// The tables, in the order `--source-subset` prints them.
pub fn tables() -> Vec<TableSummary> {
    vec![
        TableSummary { name: "language", rows: LANGUAGE.len() },
        TableSummary { name: "psi", rows: PSI_MEMBERS.len() },
        TableSummary { name: "stdlib", rows: STDLIB.len() },
        TableSummary { name: "detekt-api", rows: DETEKT_API.len() },
    ]
}
