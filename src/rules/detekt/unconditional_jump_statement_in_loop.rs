//! detekt `UnconditionalJumpStatementInLoop` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnconditionalJumpStatementInLoop.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnconditionalJumpStatementInLoop",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The name in a `label@` or `@label` (`getLabelName()`), without backticks.
fn label_name<'a>(f: &KtFile<'a>, owner: u32) -> Option<&'a [u8]> {
    let q = f.tree.child(owner, K::LabelQualifier)?;
    let mut t = f.text(q);
    if let [b'@', rest @ ..] = t {
        t = rest;
    }
    if let [rest @ .., b'@'] = t {
        t = rest;
    }
    if t.len() >= 2 && t[0] == b'`' {
        t = &t[1..t.len() - 1];
    }
    Some(t)
}

/// `return x ?: break`, `return x ?: continue`.
fn is_followed_by_elvis_jump(f: &KtFile, ret: u32) -> bool {
    let tree = f.tree;
    let Some(returned) = tree.children(ret).find(|&c| tree.k(c) != K::LabelQualifier) else { return false };
    tree.k(returned) == K::Binary && f.op_kind(returned) == T::Elvis && tree.children(returned).nth(2).map_or(false, |r| matches!(tree.k(r), K::Break | K::Continue))
}

/// detekt's `isJumpStatement`: a `break`, a `continue`, or a `return` that is not followed by an
/// elvis jump and has, among the siblings before it, nothing that holds a jump statement (by this
/// same definition, so an earlier `return` that itself comes after a jump does not count).
fn is_jump_statement(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    match tree.k(n) {
        K::Break | K::Continue => true,
        K::Return => {
            if is_followed_by_elvis_jump(f, n) {
                return false;
            }
            let Some(parent) = tree.parent_of(n) else { return true };
            // The siblings before `n` are the nodes from the parent's first child up to `n`.
            !(parent + 1..n).any(|d| matches!(tree.k(d), K::Break | K::Continue | K::Return) && is_jump_statement(f, d))
        }
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::For, K::While, K::DoWhile]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(body) = tree.child(n, K::Body).and_then(|b| tree.first_child(b)) else { return };
        let found = if tree.k(body) == K::Block {
            // Only a statement that is itself a jump counts: not a labeled or annotated one.
            if !tree.children(body).any(|c| matches!(tree.k(c), K::Break | K::Continue | K::Return)) {
                return;
            }
            // For a labeled loop, the statements are looked at only up to the first one whose
            // first `continue` (anywhere inside it) names the loop's label.
            let label = tree.parent_of(n).filter(|&p| tree.k(p) == K::Labeled).and_then(|p| label_name(f, p));
            let mut found = false;
            for c in tree.children(body) {
                if let Some(label) = label {
                    let first_continue = (c..tree.end[c as usize]).find(|&d| tree.k(d) == K::Continue);
                    if first_continue.map_or(false, |d| label_name(f, d) == Some(label)) {
                        break;
                    }
                }
                if is_jump_statement(f, c) {
                    found = true;
                    break;
                }
            }
            found
        } else {
            is_jump_statement(f, body)
        };
        if found {
            out.node(
                f,
                n,
                "This loop contains an unconditional jump expression which essentially renders it useless as it will exit the loop during the first iteration.",
            );
        }
    }
}
