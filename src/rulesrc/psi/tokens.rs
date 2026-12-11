//! Element types. **Frozen interface (E0); owner: P-psi.**
//!
//! Element types are compared by identity in rules (`node.elementType == KtTokens.EQ`,
//! `operationToken in KtTokens.AUGMENTED_ASSIGNMENTS`, `hasModifier(KtTokens.PRIVATE_KEYWORD)`):
//! an `ElementType` is an index into `ELEMENT_TYPES`, so equality is index equality.
//!
//! E0 ships a seed table (index 0 `UNKNOWN` and a few constants, so the shapes are exercised).
//! P-psi replaces `ELEMENT_TYPES` / `TOKEN_SETS` by generated tables (extend
//! `tools/rulesrc/GenTables.kt` to dump the `KtTokens`, `KtNodeTypes`, `KtStubElementTypes`,
//! `KDocTokens` and `TokenType` fields and every `TokenSet` field, then `gen-rust.py` to emit them
//! into `gen.rs`), keeping index 0 `UNKNOWN`.

use crate::rulesrc::allow::{Args, Arity, Evidence, Gens, Host, HostClass, MemberKind, Owner, Row, RowStatus, Source, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::value::{Unwind, Value};

/// An `IElementType`: index into `ELEMENT_TYPES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementType(pub u16);

impl ElementType {
    /// Index 0 of every table: an element whose type the view does not know.
    pub const UNKNOWN: ElementType = ElementType(0);

    pub fn info(self) -> &'static ElementTypeInfo {
        &ELEMENT_TYPES[self.0 as usize]
    }
}

/// The class holding an element type constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    None,
    KtTokens,
    KtNodeTypes,
    KtStubElementTypes,
    KDocTokens,
    /// `com.intellij.psi.TokenType` (`WHITE_SPACE`, `ERROR_ELEMENT`, `BAD_CHARACTER`).
    TokenType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementTypeInfo {
    /// `toString()` of the element type (`private`, `CALL_EXPRESSION`, `IDENTIFIER`).
    pub debug: &'static str,
    pub holder: Holder,
    /// The constant's field name (`PRIVATE_KEYWORD`).
    pub field: &'static str,
    pub composite: bool,
    /// A `KtModifierKeywordToken` (`is KtModifierKeywordToken` tests it).
    pub modifier_keyword: bool,
    /// A `KtKeywordToken` that is soft (`isSoft`).
    pub soft: bool,
}

const fn tok(debug: &'static str, holder: Holder, field: &'static str, composite: bool, modifier_keyword: bool, soft: bool) -> ElementTypeInfo {
    ElementTypeInfo { debug, holder, field, composite, modifier_keyword, soft }
}

/// Every element type. E0: a seed (see the module doc).
pub static ELEMENT_TYPES: &[ElementTypeInfo] = &[
    tok("UNKNOWN", Holder::None, "", false, false, false),
    tok("kotlin.FILE", Holder::KtStubElementTypes, "FILE", true, false, false),
    tok("WHITE_SPACE", Holder::TokenType, "WHITE_SPACE", false, false, false),
    tok("IDENTIFIER", Holder::KtTokens, "IDENTIFIER", false, false, false),
    tok("private", Holder::KtTokens, "PRIVATE_KEYWORD", false, true, true),
    tok("CALL_EXPRESSION", Holder::KtNodeTypes, "CALL_EXPRESSION", true, false, false),
];

/// Every `TokenSet` constant: holder, field, members. E0: none.
pub static TOKEN_SETS: &[(Holder, &str, &[u16])] = &[];

/// The element type of a holder's constant.
pub fn by_field(holder: Holder, field: &str) -> Option<ElementType> {
    ELEMENT_TYPES.iter().position(|t| t.holder == holder && t.field == field).map(|i| ElementType(i as u16))
}

/// A token set by holder and field name, as its element types.
pub fn token_set(holder: Holder, field: &str) -> Option<Vec<ElementType>> {
    TOKEN_SETS.iter().find(|(h, n, _)| *h == holder && *n == field).map(|(_, _, ts)| ts.iter().map(|&i| ElementType(i)).collect())
}

fn holder_class(h: Holder) -> Option<HostClass> {
    match h {
        Holder::KtTokens => Some(HostClass::KtTokens),
        Holder::KtNodeTypes => Some(HostClass::KtNodeTypes),
        Holder::KtStubElementTypes => Some(HostClass::KtStubElementTypes),
        Holder::None | Holder::KDocTokens | Holder::TokenType => None,
    }
}

fn constant(_: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    Ok(Value::ElementType(ElementType(a.data as u16)))
}

/// Register every holder constant as a `Constant` row (and, in P-psi, token sets and the
/// `IElementType` / `TokenSet` members: `contains`, `toString`). Rows start `Unverified`: P-psi
/// marks a constant `Verified` once the leaf typing that produces it is proven by the members
/// dump (`elementType` of every leaf in `tests/rulesrc/members`).
pub fn register(t: &mut Table) {
    for (i, info) in ELEMENT_TYPES.iter().enumerate() {
        let Some(holder) = holder_class(info.holder) else { continue };
        t.add(Row {
            source: Source::Psi,
            owner: Owner::Class(ClassRef::Host(holder)),
            name: info.field,
            kind: MemberKind::Constant,
            arity: Arity::exactly(0),
            params: &[],
            extension: false,
            import: None,
            gens: Gens::Both,
            status: RowStatus::Unverified,
            evidence: Evidence::None,
            inline: false,
            f: constant,
            data: i as u32,
            doc: "element type constant (identity)",
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_found_by_holder_and_field() {
        let p = by_field(Holder::KtTokens, "PRIVATE_KEYWORD").unwrap();
        assert!(p.info().modifier_keyword);
        assert_eq!(by_field(Holder::KtNodeTypes, "PRIVATE_KEYWORD"), None);
        assert_eq!(ElementType::UNKNOWN.info().debug, "UNKNOWN");
        assert_eq!(token_set(Holder::KtTokens, "MODIFIER_KEYWORDS"), None);
        let mut t = Table::new();
        register(&mut t);
        assert!(t.named("PRIVATE_KEYWORD").iter().any(|&id| t.row(id).data == p.0 as u32));
    }
}
