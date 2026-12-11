//! `standard:no-empty-file` (`NoEmptyFileRule`): a file with nothing but a package directive,
//! imports, comments and white space. In a script, what follows the package directive and imports
//! is the script's body, whose comments count: a script is empty only if nothing follows them.

use super::util::*;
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
        // Any token outside the package directive and the imports is code.
        let mut head = 0u32;
        let mut head_end = 0u32;
        for n in tree.children(0) {
            if matches!(tree.k(n), K::PackageDirective | K::ImportList) {
                head += tree.tok_end[n as usize] - tree.tok_start[n as usize];
                head_end = head_end.max(tree.tok_end[n as usize]);
            }
        }
        if tok_count(f) > head {
            return;
        }
        if f.script || f.path.ends_with(".kts") {
            let after = if head_end == 0 { 0 } else { f.tok(head_end - 1).end };
            let shebang = crate::kotlin::token::CommentKind::Shebang;
            if f.lexed.comments.iter().any(|c| c.start >= after && c.kind != shebang) {
                return;
            }
        }
        let name = f.path.rsplit(['/', '\\']).next().unwrap_or(f.path);
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        out.ktlint(bom, &format!("File '{name}' should not be empty"));
        out.sig_visiting(0);
    }
}
