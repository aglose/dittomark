//! PSI members. **Frozen interface (E0); owner: P-psi.** Rows are added one verified member at
//! a time.
//!
//! Two kinds of row:
//! - `PsiMember`: a property or a method without arguments (`text`, `parent`,
//!   `calleeExpression`, `valueArguments`, `isLocal`, `startOffset`): a pure function of the
//!   element. These are what `greenlight dump --psi-members` prints (`dump.rs`) and what
//!   `tests/rulesrc/members/*.members` (written by `tools/rulesrc/members-dump.sh` from the real
//!   compiler) proves, row by row; a row whose dump differs from real PSI on any corpus file is
//!   removed (or left `verified: false`), not patched;
//! - rows with arguments or lambdas (`hasModifier(token)`, `getStrictParentOfType<T>()`,
//!   `collectDescendantsOfType<T> { }`, `isAncestor(e, strict)`, `PsiTreeUtil.*`): `allow::Row`s
//!   registered directly in `register`, each proven by a conformance probe
//!   (`tools/rulesrc/probe`).
//!
//! Members that reach comments or KDoc (`nextSibling` onto a comment, `docComment`,
//! `allChildren` of a declaration with KDoc...) are registered `RowStatus::Refused(
//! RefusalKind::CommentNavigation)` where they cannot be proven safe: the refusal names them.

use super::{ElementType, FileCx, PsiId};
use crate::rulesrc::allow::{Args, Arity, Evidence, Gens, Host, MemberKind, Owner, Row, RowStatus, Source, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::spec::Stop;
use crate::rulesrc::value::{KStr, Unwind, Value};

/// The value of a zero-argument member, independent of the evaluator (so the dump prints it and
/// the evaluator converts it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberValue {
    Null,
    Bool(bool),
    Int(i32),
    /// Text of the file, by byte range.
    Slice(u32, u32),
    Str(String),
    Node(PsiId),
    Nodes(Vec<PsiId>),
    ElementType(ElementType),
    /// `FqName` / `Name` values print as their string; at run time they are host values
    /// (`HostClass::FqName` / `Name`, P-psi).
    FqName(String),
    Name(String),
    /// A `TextRange`, UTF-16.
    Range(u32, u32),
}

/// A zero-argument member of a PSI class.
#[derive(Clone, Copy)]
pub struct PsiMember {
    /// The PSI class (simple name) it is declared on; subclasses inherit it.
    pub owner: &'static str,
    pub name: &'static str,
    pub kind: MemberKind,
    pub gens: Gens,
    /// `true` once its dump lines equal real PSI's on the member corpus.
    pub verified: bool,
    /// Printed by the dump (only cheap, total members: no `parents`).
    pub dump: bool,
    pub get: fn(&FileCx<'_>, PsiId) -> MemberValue,
}

/// The members. E0: none.
pub static MEMBERS: &[PsiMember] = &[];

/// The member lines of element `n` in `members-v1` (`MembersDump.kt`'s blocks, in its order:
/// a later block's line replaces an earlier one of the same key; `None` removes it, for a key
/// whose later block greenlight does not print).
pub fn dump_lines(_cx: &FileCx<'_>, _n: PsiId, _fmt: &dyn Fn(&super::dump::Printed) -> String, _out: &mut std::collections::BTreeMap<String, Option<String>>) {}

/// A member's value as a run-time value. `FqName`/`Name` become host values in P-psi; until then
/// they are strings (no row returns them while `MEMBERS` is empty).
pub fn to_value(cx: &FileCx<'_>, v: MemberValue) -> Value {
    match v {
        MemberValue::Null => Value::Null,
        MemberValue::Bool(b) => Value::Bool(b),
        MemberValue::Int(i) => Value::Int(i),
        MemberValue::Slice(s, e) => {
            let src = cx.f.src;
            let (s, e) = ((s as usize).min(src.len()), (e as usize).min(src.len()));
            Value::Str(KStr::new(&String::from_utf8_lossy(&src[s..e])))
        }
        MemberValue::Str(s) | MemberValue::FqName(s) | MemberValue::Name(s) => Value::Str(KStr::new(&s)),
        MemberValue::Node(n) => Value::Psi(n),
        MemberValue::Nodes(ns) => Value::list(ns.into_iter().map(Value::Psi).collect()),
        MemberValue::ElementType(t) => Value::ElementType(t),
        MemberValue::Range(s, e) => Value::list(vec![Value::Int(s as i32), Value::Int(e as i32)]),
    }
}

fn member(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let m = &MEMBERS[a.data as usize];
    let Some(Value::Psi(n)) = a.recv else {
        return Err(h.stop(Stop::unsupported(format!("{} on a non-PSI receiver", m.name))));
    };
    let Some(file) = h.file() else {
        return Err(h.stop(Stop::unsupported(format!("{} outside a file", m.name))));
    };
    let v = (m.get)(&file, n);
    Ok(to_value(&file, v))
}

/// Register every member (and, in P-psi, the members with arguments and psiUtil functions).
pub fn register(t: &mut Table) {
    for (i, m) in MEMBERS.iter().enumerate() {
        let Some(owner) = super::classes::by_name(m.owner) else { continue };
        t.add(Row {
            source: Source::Psi,
            owner: Owner::Class(ClassRef::Psi(owner)),
            name: m.name,
            kind: m.kind,
            arity: Arity::exactly(0),
            params: &[],
            extension: false,
            import: None,
            gens: m.gens,
            status: if m.verified { RowStatus::Verified } else { RowStatus::Unverified },
            evidence: if m.verified { Evidence::MemberDump } else { Evidence::None },
            inline: false,
            f: member,
            data: i as u32,
            doc: "",
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registering_the_members_adds_one_row_each() {
        let mut t = Table::new();
        register(&mut t);
        assert_eq!(t.rows().len(), MEMBERS.len());
    }
}
