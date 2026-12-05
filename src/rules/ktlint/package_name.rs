//! `standard:package-name` (`PackageNameRule`): a package name with an underscore, or with
//! anything but letters and digits in segments that start with a lowercase letter.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:package-name")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::PackageDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if tree.descendants(n).any(|d| tree.k(d) != K::Name && tree.k(d) != K::NameRef) {
            // Modifiers before `package` (then the keyword is not the first child), or an error.
            return;
        }
        let mut toks = f.tok_range(n);
        let Some(kw) = toks.next() else { return };
        if f.tok(kw).kind != T::Package {
            return;
        }
        let names: Vec<u32> = toks.filter(|&t| f.tok(t).kind != T::Semi).collect();
        let (Some(&first), Some(&last)) = (names.first(), names.last()) else { return };
        let start = f.tok(first).start;
        let text = String::from_utf8_lossy(&f.src[start as usize..f.tok(last).end as usize]);
        if text.contains('_') {
            out.ktlint(start, "Package name must not contain underscore");
        } else if !valid(&text) {
            out.ktlint(start, "Package name contains a disallowed character");
        }
    }
}

/// `[\p{Ll}_][\p{Lu}\p{Ll}\d_]*(\.[\p{Ll}_][\p{Lu}\p{Ll}\d_]*)*`. Outside ASCII, Rust knows the
/// properties `Lowercase` and `Uppercase`, which hold the categories `Ll` and `Lu` and a few more
/// characters: a character with neither is surely not allowed; one with either is taken as
/// allowed (a finding missed rather than one made up).
fn valid(text: &str) -> bool {
    text.split('.').all(|seg| {
        let mut cs = seg.chars();
        let Some(c) = cs.next() else { return false };
        let first = if c.is_ascii() { c.is_ascii_lowercase() || c == '_' } else { c.is_lowercase() };
        first && cs.all(|c| if c.is_ascii() { c.is_ascii_alphanumeric() || c == '_' } else { c.is_lowercase() || c.is_uppercase() })
    })
}
