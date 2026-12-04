//! detekt `IteratorNotThrowingNoSuchElementException` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/IteratorNotThrowingNoSuchElementException.kt
//! Default options: {}

use super::iterator_has_next_calls_next_method::{find_function_by_name, has_super_name, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "IteratorNotThrowingNoSuchElementException",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !has_super_name(f, n, b"Iterator") {
            return;
        }
        let Some(next) = find_function_by_name(f, n, b"next") else { return };
        // A `throw` of a call written exactly `NoSuchElementException(…)`; a qualified name
        // (`throw java.util.NoSuchElementException()`) does not count.
        let throws = tree.descendants(next).any(|d| {
            tree.k(d) == K::Throw
                && tree.first_child(d).map_or(false, |thrown| {
                    tree.k(thrown) == K::Call && tree.first_child(thrown).map(|c| f.text(c)) == Some(b"NoSuchElementException")
                })
        });
        if !throws {
            report_at_name(
                f,
                n,
                out,
                "This implementation of Iterator does not correctly implement the next() method as it doesn't throw a NoSuchElementException when no elements remain in the Iterator.",
            );
        }
    }
}
