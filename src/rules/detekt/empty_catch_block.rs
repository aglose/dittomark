//! detekt `EmptyCatchBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyCatchBlock.kt
//! Default options: {"allowedExceptionNameRegex": "_|(ignore|expected).*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyCatchBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// The message of detekt's `EmptyRule`, shared by the rules of the set that report a block.
pub(super) const EMPTY_BLOCK: &str = "This empty block of code can be removed.";

/// `PsiElement.hasCommentInside()` for a block or class body that has no child node: any comment
/// between its braces is then a direct child, which is what detekt looks for.
pub(super) fn has_comment_inside(f: &KtFile, n: u32) -> bool {
    let (start, end) = f.span(n);
    let comments = &f.lexed.comments;
    let i = comments.partition_point(|c| c.start < start);
    i < comments.len() && comments[i].start < end
}

/// `EmptyRule.checkBlockExpr`: the expression is a `{ … }` block (`KtBlockExpression`) with no
/// child element (`children.isEmpty()`: statements, errors) and no comment in it. A lone `;` is
/// a leaf, so `{ ; }` is empty too; `;;` is one token that no statement can start with, and the
/// error element the parser leaves for it is a child (`{ ;; }` is not empty).
pub(super) fn is_empty_block(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    tree.k(n) == K::Block
        && tree.end[n as usize] == n + 1
        && tree.tok_end[n as usize] > tree.tok_start[n as usize]
        && f.first_tok(n).kind == T::LBrace
        && !has_comment_inside(f, n)
}

pub struct Rule {
    /// `allowedExceptionNameRegex`; `None` if greenlight's matcher cannot compile the pattern.
    allowed: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let pattern = cfg.str("allowedExceptionNameRegex", "_|(ignore|expected).*");
        self.allowed = match Regex::new(&pattern) {
            Ok(re) => Some(re),
            Err(e) => {
                // detekt would fail on a pattern Java rejects; one greenlight cannot read allows no name.
                eprintln!("greenlight: EmptyCatchBlock: allowedExceptionNameRegex `{pattern}` is not supported ({e}); no exception name is exempt");
                None
            }
        };
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Catch]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `catchBody`: the clause's block.
        let Some(block) = f.tree.child(n, K::Block) else { return };
        if !is_empty_block(f, block) {
            return;
        }
        // `isAllowedExceptionName`: the name of the clause's parameter (`catchParameter` is null
        // unless there is exactly one) matches the pattern as a whole.
        if let Some(re) = &self.allowed {
            let mut params = value_params(f, n);
            if let (Some(p), None) = (params.next(), params.next()) {
                if f.name(p).and_then(|name| std::str::from_utf8(name).ok()).map_or(false, |name| re.matches(name)) {
                    return;
                }
            }
        }
        out.node(
            f,
            block,
            "Empty catch block detected. If the exception can be safely ignored, name the exception according to one of the exemptions as per the configuration of this rule.",
        );
    }
}
