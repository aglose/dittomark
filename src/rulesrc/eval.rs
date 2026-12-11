//! The evaluator's interface.
//!
//! **Frozen interface (WP01); there is no evaluator in v0.2.4, and nothing here runs a rule.**
//! WP09 implements [`Evaluator`], WP10 the stdlib rows it calls, WP11 the detekt API rows, the
//! [`Sink`] that turns reports into engine findings, and the `rules::KtRule` that the registry
//! hook (`super::attach`) registers for each admitted rule.
//!
//! What detekt does, which an implementation must do too (measured by the probe rule sets,
//! `tools/rulesrc/PROBE-FINDINGS.md`):
//!
//! - **A fresh rule instance per file.** Fields are per-file state.
//! - **Order**: `preVisit`, `visit` (which calls `visitKtFile` through `accept`), `postVisit`.
//!   Each element is offered to the most specific `visit*` method of its class, whose default
//!   body delegates up the `KtVisitor` chain to `visitElement`, which visits the children.
//! - **Pruning**: an override that does not call `super.visitX(…)` visits nothing below.
//! - **All or nothing per file**: when evaluation stops ([`Stop`]), every report the rule made
//!   on that file is dropped. A miss, never a partial or extra finding.

use super::ir::Program;
use super::psi::{PsiNode, PsiView};
use super::spec::SrcLoc;
use super::value::Value;
use crate::config::RuleConfig;

/// Where a finding points: detekt's `Entity`, before it is resolved to a line and column and a
/// baseline signature (WP11, from `PROBE-FINDINGS.md` section 4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntityAt {
    /// `Entity.from(element)`: the element's start (its KDoc or leading comment included, as
    /// PSI's text range has it).
    From(PsiNode),
    /// `Entity.atName(declaration)`: the name identifier, or the element when it has none.
    AtName(PsiNode),
    /// `Entity.atPackageOrFirstDecl(file)`.
    AtPackageOrFirstDecl(PsiNode),
}

/// One `report(…)` of a rule.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceFinding {
    pub entity: EntityAt,
    /// The message as the rule built it. (1.x: an empty message is replaced by the issue's
    /// description; `PROBE-FINDINGS.md` section 7.)
    pub message: String,
}

/// Receives a rule's reports for one file, in the order made.
pub trait Sink {
    fn report(&mut self, finding: SourceFinding);
}

/// Why evaluation of a rule on a file was abandoned. The rule's reports on that file are
/// dropped, and the stop is counted and shown (`check --stats`), never silent.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stop {
    /// The step budget ran out (a loop that does not end, or a file too large for it).
    Budget,
    /// The rule threw (`!!` on null, `error(…)`, a failed cast, an index out of bounds): detekt
    /// would have failed the whole run.
    Thrown { loc: SrcLoc, what: String },
    /// A row met a value it has no answer for: a hole in the allow-list's evidence, to be fixed
    /// by removing or correcting the row.
    Unsupported { loc: SrcLoc, what: String },
}

/// Lets a row call back into the evaluator: `list.map { … }` runs its lambda through this.
pub trait Host {
    fn view(&self) -> &dyn PsiView;
    /// Call a function value with arguments.
    fn call(&mut self, function: &Value, args: &[Value]) -> Result<Value, Stop>;
    /// `value.toString()` as Kotlin prints it.
    fn display(&mut self, value: &Value) -> Result<String, Stop>;
    /// Charge steps against the budget (a row that loops charges per iteration).
    fn charge(&mut self, steps: u32) -> Result<(), Stop>;
}

/// Runs admitted rules. One evaluator serves one worker thread.
pub trait Evaluator {
    /// Run rule number `rule` of `program.rules` over one file with its configuration: make the
    /// instance, walk the file as detekt does, and hand each report to `sink`. On `Err` the
    /// caller drops what the sink received for this file.
    fn run(&mut self, program: &Program, rule: usize, file: &dyn PsiView, config: &RuleConfig, sink: &mut dyn Sink) -> Result<(), Stop>;
}
