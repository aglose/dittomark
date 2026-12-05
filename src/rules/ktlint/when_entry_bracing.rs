//! `standard:when-entry-bracing` (`WhenEntryBracing`, ktlint_official only): when the body of one
//! entry of a `when` is a block, or one starts on a new line after its arrow, every entry's body
//! must be a block. Reported at what follows the arrow (a comment, if one comes first).

use super::trailing_comma::own_toks;
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const MSG: &str = "Body of when entry should be surrounded by braces if any when entry body is surrounded by braces or has a multiline body";

/// An entry's arrow, and the entry's own tokens and children that follow it: the starts of its
/// siblings after the arrow, as tokens.
struct Entry {
    arrow: u32,
    /// The body (the first child after the arrow) is a block.
    block: bool,
    /// White space with a line break among the siblings after the arrow.
    multiline: bool,
}

fn entry(f: &KtFile, e: u32) -> Option<Entry> {
    let tree = f.tree;
    let arrow = own_toks(f, e).find(|&t| f.tok(t).kind == T::Arrow)?;
    let after: Vec<u32> = tree.children(e).filter(|&c| tree.tok_start[c as usize] > arrow && !is_empty(f, c)).collect();
    let block = after.iter().any(|&c| tree.k(c) == K::Block);
    // The boundaries after the arrow: the start of each later child and each later own token.
    let mut starts: Vec<u32> = after.iter().map(|&c| tree.tok_start[c as usize]).collect();
    starts.extend(own_toks(f, e).filter(|&t| t > arrow));
    let multiline = starts.iter().any(|&t| {
        let (s, en) = leaves::gap_before(f, t);
        let mut nl = false;
        each_gap_leaf(f, s, en, |l| nl |= l.is_ws_with_newline(f));
        nl
    });
    Some(Entry { arrow, block, multiline })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:when-entry-bracing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let entries: Vec<(u32, Option<Entry>)> = tree.children(n).filter(|&c| tree.k(c) == K::WhenEntry).map(|c| (c, entry(f, c))).collect();
        if !entries.iter().any(|(_, e)| e.as_ref().is_some_and(|e| e.block || e.multiline)) {
            return;
        }
        for (_, e) in &entries {
            let Some(e) = e else { continue };
            if e.block {
                continue;
            }
            // The first sibling after the arrow that is not white space.
            let Some(next) = next_leaf_of_tok(f, e.arrow) else { continue };
            let leaf = if next.is_ws() { next_leaf(f, next) } else { Some(next) };
            if let Some(l) = leaf {
                out.ktlint(l.start(f), MSG);
            }
        }
    }
}
