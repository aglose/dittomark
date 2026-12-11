//! The Kotlin standard library and the JDK members rules use. **Frozen interface (E0); owner:
//! P-stdlib.** Frozen: `register`. Everything under `stdlib/` is P-stdlib's.
//!
//! Each function is a `allow::Row` (`Source::Stdlib`) whose `f` implements it over `value::Value`
//! through `allow::Host` alone (never the evaluator's types): strings with UTF-16 semantics
//! (`KStr`: `length`, `substring`, `indexOf`, `get` count UTF-16 units), collections in insertion
//! order (`ListVal`, `SetVal`, `MapVal`: `LinkedHashSet` / `LinkedHashMap` order; `hashSetOf` /
//! `HashMap` iteration order is refused, `hash-order`), lazy sequences (`SeqVal`), `Int`
//! 32-bit wrapping arithmetic, `Regex` (Java's syntax; a construct the matcher does not model is
//! refused at the call, never approximated), `buildString`, scope functions (`let`, `run`,
//! `apply`, `also`, `with`, `takeIf`; `inline: true`, passing every `Unwind` through), and the
//! exceptions the language throws as stops (`Stop::exception("IndexOutOfBoundsException", …)`).
//!
//! Every row starts `Unverified` and becomes `Verified` when its conformance cases pass
//! (`tests/rulesrc/conformance/stdlib/*.kt` run once by the real Kotlin runtime,
//! `tools/rulesrc/oracle.sh`, outputs committed beside them).
//!
//! Suggested layout (P-stdlib's to change): `strings.rs`, `collections.rs`, `sequences.rs`,
//! `ranges.rs`, `scope.rs`, `regex.rs`, `numbers.rs`, `text.rs` (StringBuilder), each with its
//! own `register` called from here.

#![allow(dead_code)]

use super::allow::Table;

/// Register the stdlib rows. E0: none.
pub fn register(_t: &mut Table) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rulesrc::allow::Source;

    #[test]
    fn the_e0_stdlib_has_no_rows() {
        let mut t = Table::new();
        register(&mut t);
        assert_eq!(t.count(Source::Stdlib), 0);
    }
}
