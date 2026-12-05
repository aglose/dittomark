//! `standard:class-naming` (`ClassNamingRule`): a class or object name starts with an upper-case
//! letter and is camel case. A backticked name is allowed in a file that imports JUnit 5
//! (`org.junit.jupiter.api…`), and a backticked keyword always.

use super::naming_util::*;
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn valid() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| ktlint_regex("[A-Z][A-Za-z\\d]*"))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:class-naming")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((off, name)) = identifier(f, n) else { return };
        if valid().matches(name) || is_keyword_between_backticks(name) {
            return;
        }
        let backticked = name.len() >= 2 && name.starts_with('`') && name.ends_with('`');
        if backticked && import_paths(f, |_, dqe| dqe.is_some_and(|t| t.starts_with("org.junit.jupiter.api"))) {
            return;
        }
        out.ktlint(off, "Class or object name should start with an uppercase letter and use camel case");
    }
}
