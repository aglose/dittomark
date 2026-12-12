//! The Kotlin standard library and the JDK members rules use. **Frozen interface (E0); owner:
//! P-stdlib.** Frozen: `register`. Everything under `stdlib/` is P-stdlib's.
//!
//! Each function is a `allow::Row` (`Source::Stdlib`) whose `f` implements it over `value::Value`
//! through `allow::Host` alone (never the evaluator's types): strings with UTF-16 semantics
//! (`KStr`: `length`, `substring`, `indexOf`, `get` count UTF-16 units), collections in insertion
//! order (`ListVal`, `SetVal`, `MapVal`: `LinkedHashSet` / `LinkedHashMap` order; `hashSetOf` /
//! `HashMap` are refused, `hash-order`), lazy sequences (`SeqVal`), `Regex` (Java's syntax; a
//! construct the matcher does not model is refused at the call, never approximated),
//! `buildString`, scope functions (`let`, `run`, `apply`, `also`, `with`, `takeIf`; `inline:
//! true`, passing every `Unwind` through), and the exceptions the language throws as stops
//! (`Stop::exception("IndexOutOfBoundsException", ...)`).
//!
//! # Evidence
//!
//! Every row is registered `Verified` / `Conformance`, and that is a claim the tests keep honest
//! (`conformance.rs`): `tests/rulesrc/conformance/stdlib/<group>.kt` is run once by the real
//! Kotlin runtime (`tools/rulesrc/stdlib-conformance.sh`, `kotlinc`) and its output committed as
//! `<group>.out`; the Rust test parses the same `.kt` cases, evaluates each expression through
//! the table with a minimal fake `Host`, and compares the rendering with the `.out` line. A row
//! that no case reaches makes the test fail: it is then removed or set `Unverified`, never
//! patched around.
//!
//! # What the evaluator must know (the contract these rows assume)
//!
//! - **Class hierarchy** for `Table::member`'s `is_sub`: [`is_builtin_subclass`] is the one the
//!   rows are written against (`List <: Collection <: Iterable`, `MutableList <: List`,
//!   `String <: CharSequence`, ...). `Host::class_of` returns `List` / `MutableList` by
//!   `ListVal::read_only` (likewise `Set` and `Map`), `Int` / `Long` / `Double` / `Char` /
//!   `Boolean` / `String` / `Pair` / `Triple` / `IntRange` / `Sequence` / `Function` by the value,
//!   and a `Value::Host`'s own `class()`.
//! - **Map entries** and `withIndex()` values are [`EntryVal`] / [`IndexedVal`] host values;
//!   `for ((k, v) in map)` iterates `map_entries`.
//! - **Operators** the evaluator lowers to calls use these row names: `get`, `set`, `contains`
//!   (`in`), `plus`, `minus`, `plusAssign`, `minusAssign`, `rangeTo`, `component1..5`,
//!   `compareTo`, `iterator`-free iteration via [`util::iter`].
//! - Nullable receivers: `orEmpty` on a null of unknown static type stops (`String?` and
//!   `List?` cannot be told apart without types; the evaluator answers `element.name.orEmpty()` of a
//!   PSI element itself: `getName()` is a `String?`); `isNullOrEmpty` / `isNullOrBlank` / `toString` /
//!   `let` / `takeIf` ... are rows of `Any` and accept null.

#![allow(dead_code)]

use super::allow::{Args, Arity, BuiltinClass, BuiltinFn, Evidence, Gens, Host, MemberKind, Owner, Row, RowStatus, Source, Table};
use super::ir::ClassRef;
use super::spec::RefusalKind;
use super::value::{Res, Unwind, Value};
use std::rc::Rc;

pub mod chars;
pub mod collections;
#[cfg(test)]
mod conformance;
pub mod maps;
pub mod mutation;
pub mod numbers;
pub mod regex;
pub mod scope;
pub mod sequences;
pub mod strings;
pub mod text;
pub mod util;

/// Register the stdlib rows.
pub fn register(t: &mut Table) {
    strings::register(t);
    chars::register(t);
    numbers::register(t);
    collections::register(t);
    maps::register(t);
    sequences::register(t);
    scope::register(t);
    regex::register(t);
    text::register(t);
}

// --- class hierarchy ---------------------------------------------------------------------------

/// Whether builtin class `a` is `b` or a subtype of it, as the rows assume (see the module doc).
/// The one builtin hierarchy: the evaluator (`Host::is_subclass`) and admission (`admit::is_sub`)
/// ask this too.
pub fn is_builtin_subclass(a: BuiltinClass, b: BuiltinClass) -> bool {
    use BuiltinClass as B;
    if a == b || b == B::Any {
        return true;
    }
    let supers: &[B] = match a {
        B::Int | B::Long | B::Double => &[B::Number, B::Comparable],
        B::Number => &[],
        B::Char | B::Boolean => &[B::Comparable],
        B::String => &[B::CharSequence, B::Comparable],
        B::StringBuilder => &[B::CharSequence],
        B::Collection => &[B::Iterable],
        B::List | B::Set => &[B::Collection, B::Iterable],
        B::MutableList => &[B::List, B::Collection, B::Iterable],
        B::MutableSet => &[B::Set, B::Collection, B::Iterable],
        B::MutableMap => &[B::Map],
        B::IntRange | B::CharRange => &[B::Iterable],
        B::RegexOption => &[B::Enum, B::Comparable],
        B::Enum => &[B::Comparable],
        _ => &[],
    };
    supers.contains(&b)
}

/// `is_sub` for `Table::member` over builtin classes only (what the conformance tests use).
pub fn is_sub(a: ClassRef, b: ClassRef) -> bool {
    match (a, b) {
        (ClassRef::Builtin(x), ClassRef::Builtin(y)) => is_builtin_subclass(x, y),
        _ => a == b,
    }
}

// --- host values -------------------------------------------------------------------------------

/// A primitive's `toString()`, `None` for a value that needs the evaluator.
pub fn prim_string(v: &Value) -> Option<String> {
    Some(match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Long(l) => l.to_string(),
        Value::Double(d) => numbers::double_to_string(*d),
        Value::Char(c) => String::from_utf16_lossy(&[*c]),
        Value::Str(s) if s.as_str().is_some() => s.to_string_lossy(),
        _ => return None,
    })
}

pub(crate) fn prim_eq(a: &Value, b: &Value) -> Option<bool> {
    let prim = |v: &Value| matches!(v, Value::Null | Value::Bool(_) | Value::Int(_) | Value::Long(_) | Value::Double(_) | Value::Char(_) | Value::Str(_));
    if prim(a) && prim(b) {
        Some(match (a, b) {
            (Value::Double(x), Value::Double(y)) => x.to_bits() == y.to_bits() || x == y,
            _ => a.same(b),
        })
    } else {
        None
    }
}

/// `Map.Entry` and `IndexedValue` are the evaluator's (`value::EntryVal`, `value::IndexedVal`):
/// one type each, so what a row makes the evaluator destructures and what the evaluator makes
/// (`for ((k, v) in map)`) a row reads.
pub use super::value::{EntryVal, IndexedVal};

pub fn entry(key: Value, value: Value) -> Value {
    Value::Host(Rc::new(EntryVal { key, value }))
}

pub fn indexed(index: i32, value: Value) -> Value {
    Value::Host(Rc::new(IndexedVal { index, value }))
}

/// The entries of a map, in order, as `Map.Entry` values (`for ((k, v) in map)`).
pub fn map_entries(m: &super::value::MapVal) -> Vec<Value> {
    m.keys.iter().zip(&m.values).map(|(k, v)| entry(k.clone(), v.clone())).collect()
}

// --- row builder -------------------------------------------------------------------------------

/// A row under construction (one function, any number of owners).
pub(crate) struct D {
    owners: Vec<Owner>,
    name: &'static str,
    kind: MemberKind,
    arity: Arity,
    params: &'static [&'static str],
    extension: bool,
    import: Option<&'static str>,
    inline: bool,
    f: BuiltinFn,
    data: u32,
    doc: &'static str,
    status: RowStatus,
}

impl D {
    fn new(owners: Vec<Owner>, name: &'static str, kind: MemberKind, min: u8, max: u8, extension: bool, f: BuiltinFn) -> D {
        D { owners, name, kind, arity: Arity::range(min, max), params: &[], extension, import: None, inline: false, f, data: 0, doc: "", status: RowStatus::Verified }
    }

    /// Parameter names, for named arguments.
    pub fn p(mut self, p: &'static [&'static str]) -> D {
        self.params = p;
        self
    }

    /// Calls back into the evaluator with a lambda that may hold a non-local `return`.
    pub fn inl(mut self) -> D {
        self.inline = true;
        self
    }

    pub fn d(mut self, doc: &'static str) -> D {
        self.doc = doc;
        self
    }

    pub fn data(mut self, d: u32) -> D {
        self.data = d;
        self
    }

    /// Refused on purpose.
    pub fn refused(mut self, k: RefusalKind) -> D {
        self.status = RowStatus::Refused(k);
        self
    }

    /// Written but not proven.
    pub fn pending(mut self) -> D {
        self.status = RowStatus::Unverified;
        self
    }

    pub fn import(mut self, pkg: &'static str) -> D {
        self.import = Some(pkg);
        self
    }

    pub fn add(self, t: &mut Table) {
        let evidence = match self.status {
            RowStatus::Verified => Evidence::Conformance,
            _ => Evidence::None,
        };
        for owner in &self.owners {
            t.add(Row {
                source: Source::Stdlib,
                owner: *owner,
                name: self.name,
                kind: self.kind,
                arity: self.arity,
                params: self.params,
                extension: self.extension,
                import: self.import,
                gens: Gens::Both,
                status: self.status.clone(),
                evidence,
                inline: self.inline,
                f: self.f,
                data: self.data,
                doc: self.doc,
                implicit: None,
            });
        }
    }
}

fn cls(cs: &[BuiltinClass]) -> Vec<Owner> {
    cs.iter().map(|c| Owner::Class(ClassRef::Builtin(*c))).collect()
}

/// A member method of the classes.
pub(crate) fn mem(cs: &[BuiltinClass], name: &'static str, min: u8, max: u8, f: BuiltinFn) -> D {
    D::new(cls(cs), name, MemberKind::Method, min, max, false, f)
}

/// An extension method on the classes.
pub(crate) fn ext(cs: &[BuiltinClass], name: &'static str, min: u8, max: u8, f: BuiltinFn) -> D {
    D::new(cls(cs), name, MemberKind::Method, min, max, true, f)
}

/// A member property.
pub(crate) fn prop(cs: &[BuiltinClass], name: &'static str, f: BuiltinFn) -> D {
    D::new(cls(cs), name, MemberKind::Property, 0, 0, false, f)
}

/// An extension property.
pub(crate) fn eprop(cs: &[BuiltinClass], name: &'static str, f: BuiltinFn) -> D {
    D::new(cls(cs), name, MemberKind::Property, 0, 0, true, f)
}

/// A top-level function of a package (`kotlin.collections`).
pub(crate) fn top(pkg: &'static str, name: &'static str, min: u8, max: u8, f: BuiltinFn) -> D {
    D::new(vec![Owner::TopLevel(pkg)], name, MemberKind::Function, min, max, false, f)
}

/// A constructor (`Regex(...)`, `Pair(...)`). One of a class the lowering names
/// (`lower::builtin_by_name`: `Regex`, `StringBuilder`, `Pair`, `ArrayList`, ...) is a row of that
/// class, because the lowering resolves `Regex(...)` to the class and then asks the table for the
/// class's constructor row. Any other (`HashMap`, refused) is registered under its package.
pub(crate) fn ctor(pkg: &'static str, name: &'static str, min: u8, max: u8, f: BuiltinFn) -> D {
    let owner = match ctor_class(name) {
        Some(c) => Owner::Class(ClassRef::Builtin(c)),
        None => Owner::TopLevel(pkg),
    };
    D::new(vec![owner], name, MemberKind::Constructor, min, max, false, f)
}

/// The builtin class a constructor name stands for (the lowering's `builtin_by_name`).
fn ctor_class(name: &str) -> Option<BuiltinClass> {
    use BuiltinClass as B;
    Some(match name {
        "Regex" => B::Regex,
        "StringBuilder" => B::StringBuilder,
        "Pair" => B::Pair,
        "Triple" => B::Triple,
        "ArrayList" => B::MutableList,
        "LinkedHashSet" => B::MutableSet,
        "LinkedHashMap" => B::MutableMap,
        "List" => B::List,
        _ => return None,
    })
}

/// A static member of a class (`Regex.escape`).
pub(crate) fn stat(c: BuiltinClass, name: &'static str, min: u8, max: u8, f: BuiltinFn) -> D {
    D::new(cls(&[c]), name, MemberKind::Static, min, max, false, f)
}

/// A static constant (`RegexOption.IGNORE_CASE`).
pub(crate) fn konst(c: BuiltinClass, name: &'static str, f: BuiltinFn) -> D {
    D::new(cls(&[c]), name, MemberKind::Constant, 0, 0, false, f)
}

pub(crate) const KOTLIN: &str = "kotlin";
pub(crate) const COLLECTIONS: &str = "kotlin.collections";
pub(crate) const TEXT: &str = "kotlin.text";
pub(crate) const SEQUENCES: &str = "kotlin.sequences";
pub(crate) const COMPARISONS: &str = "kotlin.comparisons";

pub(crate) type Hd<'a> = &'a mut dyn Host;

/// An unwind carrying a stop, for a lookup that cannot happen.
pub(crate) fn never(h: &dyn Host, what: &str) -> Unwind {
    util::unsup(h, what)
}

pub(crate) fn ok(v: Value) -> Res<Value> {
    Ok(v)
}

/// Used by `Args`-taking rows that ignore their arguments.
pub(crate) fn no_args(_: &Args<'_>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hierarchy_is_the_one_the_rows_assume() {
        use BuiltinClass as B;
        assert!(is_builtin_subclass(B::MutableList, B::Iterable));
        assert!(is_builtin_subclass(B::String, B::CharSequence));
        assert!(is_builtin_subclass(B::String, B::Any));
        assert!(!is_builtin_subclass(B::Map, B::Iterable));
        assert!(!is_builtin_subclass(B::Sequence, B::Iterable));
        assert!(!is_builtin_subclass(B::List, B::MutableList));
    }
}
