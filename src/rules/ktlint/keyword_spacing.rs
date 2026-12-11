//! `standard:keyword-spacing` (`SpacingAroundKeywordRule`): white space after `if`, `else`,
//! `for`, `while`, `do`, `try`, `when`, `catch` and `finally`; none between `get`/`set` and its
//! `(`; no line break between `}` and `else`, `catch` or `finally`.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn keyword(f: &KtFile, t: u32, out: &mut Sink) {
    let tk = f.tok(t);
    if !next_leaf_of_tok(f, t).is_some_and(|l| l.is_ws()) {
        let text = String::from_utf8_lossy(tk.text(f.src));
        out.ktlint(tk.end, format!("Missing spacing after \"{text}\""));
    }
}

/// `else`, `catch` or `finally` on a new line after the `}` of a block (for `else`, the block of
/// its own `if`'s then-branch).
fn no_newline_before(f: &KtFile, t: u32, is_else: bool, out: &mut Sink) {
    let Some(ws) = prev_leaf_of_tok(f, t) else { return };
    if !ws.is_ws_with_newline(f) {
        return;
    }
    if is_else && owner_kind(f, t) == K::WhenEntry {
        return;
    }
    let Some(Leaf::Tok(rb)) = prev_leaf(f, ws) else { return };
    if f.tok(rb).kind != T::RBrace {
        return;
    }
    let block = owner(f, rb);
    if f.tree.k(block) != K::Block {
        return;
    }
    if is_else {
        let gp = f.tree.parent_of(block).and_then(|p| f.tree.parent_of(p));
        if gp != Some(owner(f, t)) {
            return;
        }
    }
    let tk = f.tok(t);
    let text = String::from_utf8_lossy(tk.text(f.src));
    out.ktlint(tk.start, format!("Unexpected newline before \"{text}\""));
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:keyword-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::If, T::Else, T::For, T::While, T::Do, T::Try, T::When]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        keyword(f, t, out);
        if f.tok(t).kind == T::Else {
            no_newline_before(f, t, true, out);
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Catch, K::Finally, K::PropertyAccessor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::PropertyAccessor {
            // `get` / `set` with a parameter list: nothing between it and the `(`.
            let Some(vpl) = f.tree.child(n, K::ValueParameterList) else { return };
            let Some(lpar) = first_tok(f, vpl) else { return };
            let kw = lpar - 1;
            if f.tok(lpar).kind != T::LPar || !matches!(f.tok(kw).text(f.src), b"get" | b"set") {
                return;
            }
            if next_leaf_of_tok(f, kw).is_some_and(|l| l.is_ws()) {
                let tk = f.tok(kw);
                let text = String::from_utf8_lossy(tk.text(f.src));
                out.ktlint(tk.start, format!("Unexpected spacing after \"{text}\""));
                // ktlint emits it while visiting the keyword.
                out.visiting_leaf(tk.start, tk.end);
            }
            return;
        }
        let Some(t) = first_tok(f, n) else { return };
        let before = out.raw.len();
        keyword(f, t, out);
        no_newline_before(f, t, false, out);
        let tk = f.tok(t);
        for r in &mut out.raw[before..] {
            r.alt = (tk.start, tk.end);
        }
    }
}
