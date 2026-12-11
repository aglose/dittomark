//! Admission. **Frozen interface (E0); owner: P-lower.** A rule is admitted whole or refused
//! whole, decided over the call graph reachable from its entry points, by name and arity (not
//! over every same-named member). Frozen: `LANGUAGE`, `Entry`, `entry_points`, `admit_rule`,
//! `admit_provider`.
//!
//! Entry points of a rule class: its constructor (superclass constructor arguments, property
//! initialisers, `init` blocks, delegates), every override of a visitor method, `visit`,
//! `preVisit`, `postVisit`, `visitCondition`, and the identity members (`ruleName`, `ruleId`,
//! `issue`, `defaultRuleIdAliases`, `description`). Of a provider: `ruleSetId`, `instance`.
//! Edges: `Callee::Fun` (one), `Callee::Ext` (each candidate), `Callee::Method(name)` (every
//! project method of that name and arity on a class the receiver could be, every row of that
//! name and arity), `Expr::Get` likewise for properties, `Callee::Ctor`, globals, objects, enum
//! entries, lambdas, callable references, and the host base's overridable members (a project
//! override of `visitX` reached through the walker).
//!
//! A rule is refused, with the first blocking construct in a deterministic order (entry points
//! in declaration order, then depth-first in source order), when its graph reaches a
//! `Body::Refused`, a row that is not `Verified` (`unknown-member`) or is `Refused(kind)`, a
//! visitor hook outside the delegation table (`unknown-hook`), a type-resolution marker on its
//! class or a base (`typed`), mutable state shared across files (`shared-state`), or its
//! provider is refused (`provider`).

#![allow(dead_code)]

use super::allow::{LangRow, Table};
use super::ir::{ClassId, FunId, GlobalId, Program, RuleEntry};
use super::spec::{Admission, ApiGen, Refusal, SrcLoc};

/// The language subset lowering accepts, for `--source-subset`: one row per construct, added by
/// P-lower as each is lowered and proven (`tests/fixtures/rulesrc/lang/*`). E0: none.
pub static LANGUAGE: &[LangRow] = &[];

/// A root of the call graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The constructor and initialisers of a class (and its project superclasses').
    Ctor(ClassId),
    Fun(FunId),
    Global(GlobalId),
}

/// The entry points of a rule or provider class. E0: its constructor.
pub fn entry_points(_p: &Program, class: ClassId, _gen: ApiGen) -> Vec<Entry> {
    vec![Entry::Ctor(class)]
}

fn not_yet(p: &Program, class: ClassId) -> Refusal {
    let at = p.classes.get(class as usize).map(|c| p.loc(c.pos)).unwrap_or(SrcLoc { file: String::new(), line: 0, col: 0 });
    Refusal::not_implemented(at)
}

/// Admit or refuse a rule class; an admitted rule comes with what P-detekt runs. E0: refused
/// (`RefusalKind::NotImplemented`).
pub fn admit_rule(p: &Program, _table: &Table, class: ClassId, _gen: ApiGen) -> (Admission, Option<RuleEntry>) {
    (Admission::Refused(not_yet(p, class)), None)
}

/// Admit or refuse a provider class. E0: refused.
pub fn admit_provider(p: &Program, _table: &Table, class: ClassId, _gen: ApiGen) -> Admission {
    Admission::Refused(not_yet(p, class))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rulesrc::spec::RefusalKind;

    #[test]
    fn the_e0_admission_refuses_everything() {
        let p = Program::default();
        let (a, e) = admit_rule(&p, Table::global(), 0, ApiGen::V2);
        let Admission::Refused(r) = a else { panic!("admitted") };
        assert_eq!(r.kind, RefusalKind::NotImplemented);
        assert!(e.is_none());
        assert!(matches!(admit_provider(&p, Table::global(), 0, ApiGen::V1), Admission::Refused(_)));
        assert_eq!(entry_points(&p, 3, ApiGen::V1), vec![Entry::Ctor(3)]);
        assert!(LANGUAGE.is_empty());
    }
}
