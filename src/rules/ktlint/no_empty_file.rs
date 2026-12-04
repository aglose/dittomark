//! `standard:no-empty-file` (`NoEmptyFileRule`): a file with nothing but a package directive,
//! imports, comments and white space (or a script with no statements).

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-empty-file")
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        for n in tree.children(0) {
            let has_tokens = tree.tok_end[n as usize] > tree.tok_start[n as usize];
            if has_tokens && !matches!(tree.k(n), K::PackageDirective | K::ImportList) {
                return;
            }
        }
        let name = f.path.rsplit(['/', '\\']).next().unwrap_or(f.path);
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        out.ktlint(bom, &format!("File '{name}' should not be empty"));
    }
}
