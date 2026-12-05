//! `standard:annotation` (`AnnotationRule`): annotations with arguments, several on one line, or
//! before `constructor` (ktlint_official) go each on a line of their own, as does what follows
//! them; annotations are all on one line or each on its own; `@[…]` groups stand apart from other
//! annotations; file annotations are followed by a blank line; a type argument with such an
//! annotation puts the type arguments on lines of their own.
//!
//! `ktlint_annotation_handle_annotations_with_parameters_same_as_annotations_without_parameters`
//! lists annotations (by simple name, case-sensitive; `*` for all) to treat as if they had no
//! arguments.

use super::tree_util::{child_of, own_toks, Elem};
use super::util::*;
use super::CodeStyle;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const PROP: &str = "ktlint_annotation_handle_annotations_with_parameters_same_as_annotations_without_parameters";

struct Cfg {
    official: bool,
    /// `*` is listed.
    all: bool,
    names: Vec<String>,
}

fn cfg(out: &Sink) -> Cfg {
    let p = super::props(out);
    let official = p.code_style() == CodeStyle::KtlintOfficial;
    // Unset or empty: the default, `unset` (which names no annotation). A list ktlint would read
    // as empty (every annotation then counts as having arguments) is read as the default too.
    let mut names: Vec<String> = p.get(PROP).map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    if names.is_empty() {
        names.push("unset".to_string());
    }
    Cfg { official, all: names.iter().any(|n| n == "*"), names }
}

/// One child of a node in the compiler's tree: white space, a comment, a node or a token.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Ws(u32, u32),
    Comment,
    Node(u32),
    Tok(u32),
}

/// The children of node `p`, leaves included (the white space and comments between its elements).
fn items(f: &KtFile, p: u32) -> Vec<Item> {
    let tree = f.tree;
    let mut out = Vec::new();
    let (start, end) = (tree.tok_start[p as usize], tree.tok_end[p as usize]);
    let mut kids = tree.children(p).filter(|&c| !is_empty(f, c)).peekable();
    let mut t = start;
    while t < end {
        if t > start {
            each_gap_leaf(f, f.tok(t - 1).end, f.tok(t).start, |l| {
                out.push(match l {
                    Leaf::Ws(s, e) => Item::Ws(s, e),
                    _ => Item::Comment,
                })
            });
        }
        match kids.peek() {
            Some(&c) if tree.tok_start[c as usize] <= t => {
                kids.next();
                out.push(Item::Node(c));
                t = t.max(tree.tok_end[c as usize]);
            }
            _ => {
                out.push(Item::Tok(t));
                t += 1;
            }
        }
    }
    out
}

impl Item {
    fn ws_newline(self, f: &KtFile) -> bool {
        matches!(self, Item::Ws(s, e) if text(f, s, e).contains(&b'\n'))
    }

    fn entry(self, f: &KtFile) -> Option<u32> {
        match self {
            Item::Node(n) if f.tree.k(n) == K::AnnotationEntry => Some(n),
            _ => None,
        }
    }
}

/// The annotation's simple name: the last name of its type.
fn identifier<'a>(f: &KtFile<'a>, e: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let ty = tree.child(e, K::TypeReference)?;
    let user = tree.child(ty, K::UserType)?;
    let name = tree.child(user, K::NameRef)?;
    Some(f.text(name))
}

/// `isAnnotationEntryWithValueArgumentListThatShouldBeWrapped`.
fn should_be_wrapped(f: &KtFile, c: &Cfg, n: u32) -> bool {
    if c.all {
        return false;
    }
    let tree = f.tree;
    if tree.k(n) != K::AnnotationEntry || tree.child(n, K::ValueArgumentList).is_none() {
        return false;
    }
    let id = identifier(f, n).map(|b| String::from_utf8_lossy(b).into_owned());
    !id.is_some_and(|id| c.names.iter().any(|x| *x == id))
}

/// `@receiver:` before the annotation.
fn receiver_target(f: &KtFile, e: u32) -> bool {
    let mut toks = own_toks(f, e);
    let (Some(a), Some(b), Some(c)) = (toks.next(), toks.next(), toks.next()) else { return false };
    f.tok(a).kind == T::At && f.tok_text(b) == b"receiver" && f.tok(c).kind == T::Colon
}

fn grandparent_kind(f: &KtFile, n: u32) -> Option<K> {
    let tree = f.tree;
    tree.parent_of(n).and_then(|p| tree.parent_of(p)).map(|g| tree.k(g))
}

fn in_parameter_or_argument(f: &KtFile, n: u32) -> bool {
    matches!(grandparent_kind(f, n), Some(K::ValueParameter | K::ValueArgument))
}

/// The items of `n`'s parent before `n`, nearest first, and after it.
fn split(f: &KtFile, n: u32) -> (Vec<Item>, Vec<Item>) {
    let Some(p) = f.tree.parent_of(n) else { return (Vec::new(), Vec::new()) };
    let all = items(f, p);
    let i = all.iter().position(|&x| x == Item::Node(n)).unwrap_or(all.len());
    let mut before: Vec<Item> = all[..i.min(all.len())].to_vec();
    before.reverse();
    let after = if i < all.len() { all[i + 1..].to_vec() } else { Vec::new() };
    (before, after)
}

/// `isPrecededByOtherAnnotationEntryOnTheSameLine`.
fn preceded_on_same_line(f: &KtFile, before: &[Item]) -> bool {
    before.iter().take_while(|x| !x.ws_newline(f)).any(|x| x.entry(f).is_some())
}

/// `isPrecededByOtherAnnotationEntryWithoutParametersOnTheSameLine`.
fn preceded_by_plain_on_same_line(f: &KtFile, c: &Cfg, before: &[Item]) -> bool {
    let wrapped = |x: &Item| matches!(x, Item::Node(n) if should_be_wrapped(f, c, *n));
    before.iter().take_while(|x| !x.ws_newline(f) && !wrapped(x)).any(|x| x.entry(f).is_some() && !wrapped(x))
}

/// `shouldWrapAnnotations` of a modifier list, annotated expression or file annotation list.
fn should_wrap(f: &KtFile, c: &Cfg, list: u32) -> bool {
    let tree = f.tree;
    let kids = items(f, list);
    let entries: Vec<u32> = kids.iter().filter_map(|x| x.entry(f)).collect();
    // An annotation with arguments.
    if entries.iter().any(|&e| should_be_wrapped(f, c, e) && !in_parameter_or_argument(f, e) && !receiver_target(f, e)) {
        return true;
    }
    // Several on the line of the last one.
    if let Some(&last) = entries.last() {
        if !in_parameter_or_argument(f, last) {
            let i = kids.iter().position(|&x| x == Item::Node(last)).unwrap_or(0);
            let before: Vec<Item> = kids[..i].iter().rev().copied().collect();
            if preceded_on_same_line(f, &before) {
                return true;
            }
        }
    }
    // Before `constructor`.
    if c.official && !entries.is_empty() {
        if let Some(p) = tree.parent_of(list) {
            let after = tree.tok_end[list as usize];
            if after < tree.tok_end[p as usize] {
                if let Elem::Tok(t) = child_of(f, p, after) {
                    if f.tok(t).soft() == Soft::Constructor {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The leaf before the leaf `l` (`prevLeaf`).
fn leaf_before_tok(f: &KtFile, t: u32) -> Option<Leaf> {
    prev_leaf_of_tok(f, t)
}

fn leaf_ws_newline(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_some_and(|l| l.is_ws_with_newline(f))
}

/// `annotationOnSameLineAsClosingParenthesisOfClassParameterList` for the leaf before an
/// annotation: white space in a class after its `:`, which follows a `)` on a line of its own.
fn after_class_parameter_list(f: &KtFile, prev: Option<Leaf>) -> bool {
    let tree = f.tree;
    let Some(l @ Leaf::Ws(s, _)) = prev else { return false };
    let _ = l;
    // The white space lies between two tokens; its parent is the node holding both.
    let t = f.lexed.toks.partition_point(|x| x.start < s) as u32;
    let Some(a) = t.checked_sub(1) else { return false };
    let parent = super::tree_util::common_parent(f, a, t);
    if tree.k(parent) != K::Class {
        return false;
    }
    // The code sibling before it is the colon, after a `)`.
    if f.tok(a).kind != T::Colon || child_of(f, parent, a) != Elem::Tok(a) {
        return false;
    }
    let Some(rpar) = a.checked_sub(1) else { return false };
    if f.tok(rpar).kind != T::RPar {
        return false;
    }
    leaf_ws_newline(f, leaf_before_tok(f, rpar))
}

const BEFORE: &str = "Expected newline before annotation";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:annotation")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::FileAnnotationList, K::ModifierList, K::Annotated, K::Annotation, K::AnnotationEntry, K::TypeArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let c = cfg(out);
        match f.tree.k(n) {
            K::FileAnnotationList => {
                self.list(f, &c, n, out);
                file_list(f, n, out);
            }
            K::ModifierList | K::Annotated => self.list(f, &c, n, out),
            K::Annotation => group(f, n, out),
            K::AnnotationEntry => entry(f, n, out),
            K::TypeArgumentList => type_args(f, &c, n, out),
            _ => {}
        }
    }
}

impl Rule {
    /// `visitAnnotationList`.
    fn list(&self, f: &KtFile, c: &Cfg, n: u32, out: &mut Sink) {
        if is_empty(f, n) || !should_wrap(f, c, n) {
            return;
        }
        let tree = f.tree;
        let kids = items(f, n);
        let mut index = 0;
        for (i, x) in kids.iter().enumerate() {
            let Some(e) = x.entry(f) else { continue };
            let before: Vec<Item> = kids[..i].iter().rev().copied().collect();
            if !(should_be_wrapped(f, c, e) || !preceded_by_plain_on_same_line(f, c, &before)) {
                continue;
            }
            let first = index == 0;
            index += 1;
            let prev = leaf_before_tok(f, tree.tok_start[e as usize]);
            let Some(p) = prev else { continue };
            if first && c.official && after_class_parameter_list(f, prev) {
                continue;
            }
            if !p.is_ws_with_newline(f) {
                out.ktlint(p.start(f), BEFORE);
            }
        }
        // After the last annotation: the leaf before the next code.
        if let Some(last) = kids.iter().rev().find_map(|x| x.entry(f)) {
            let next = tree.tok_end[last as usize];
            if next < tok_count(f) {
                let p = leaf_before_tok(f, next);
                if let Some(p) = p {
                    if !p.is_ws_with_newline(f) {
                        out.ktlint(p.start(f), "Expected newline after last annotation");
                    }
                }
            }
        }
        if tree.k(n) == K::Annotated {
            let end = tree.tok_end[n as usize];
            let parent = tree.parent_of(n);
            let op_next = parent.is_some_and(|p| end < tree.tok_end[p as usize] && matches!(child_of(f, p, end), Elem::Node(x) if tree.k(x) == K::OperationRef));
            if !op_next && end < tok_count(f) {
                if let Some(p) = leaf_before_tok(f, end) {
                    if !p.is_ws_with_newline(f) {
                        out.ktlint(p.start(f), "Expected newline");
                    }
                }
            }
        }
    }
}

/// `visitFileAnnotationList`: the white space before the code after file annotations must be
/// exactly one blank line.
fn file_list(f: &KtFile, n: u32, out: &mut Sink) {
    let next = f.tree.tok_end[n as usize];
    if is_empty(f, n) || next >= tok_count(f) {
        return;
    }
    let mut ws = None;
    each_gap_leaf(f, f.tok(next - 1).end, f.tok(next).start, |l| {
        if l.is_ws() {
            ws = Some(l);
        }
    });
    if ws.is_some_and(|l| l.text(f) == b"\n\n") {
        return;
    }
    out.ktlint(f.tok(next).start, "File annotations should be separated from file contents with a blank line");
}

/// `visitAnnotation`: an `@[…]` group on the line of another annotation.
fn group(f: &KtFile, n: u32, out: &mut Sink) {
    let (before, after) = split(f, n);
    let followed = after.iter().any(|x| x.entry(f).is_some());
    let next_same_line = !after.iter().take_while(|x| x.entry(f).is_none()).any(|x| x.ws_newline(f));
    let preceded = before.iter().any(|x| x.entry(f).is_some());
    let prev_same_line = !before.iter().take_while(|x| x.entry(f).is_none()).any(|x| x.ws_newline(f));
    if (followed && next_same_line) || (preceded && prev_same_line) {
        out.ktlint(f.span(n).0, "@[...] style annotations should be on a separate line from other annotations.");
    }
}

/// `visitAnnotationEntry`: on the line of an earlier annotation, while some earlier one is on
/// another line.
fn entry(f: &KtFile, n: u32, out: &mut Sink) {
    let tree = f.tree;
    let (before, _) = split(f, n);
    if !preceded_on_same_line(f, &before) {
        return;
    }
    let Some(p) = tree.parent_of(n) else { return };
    let kids = items(f, p);
    let Some(first) = kids.iter().position(|x| x.entry(f).is_some()) else { return };
    let me = kids.iter().position(|&x| x == Item::Node(n)).unwrap_or(kids.len());
    if first < me && kids[first + 1..me].iter().any(|x| x.ws_newline(f)) {
        out.ktlint(f.span(n).0, "All annotations should either be on a single line or all annotations should be on a separate line");
    }
}

/// `visitTypeArgumentList`: a type argument whose annotations must be wrapped puts every type
/// argument, and the closing `>`, on a line of its own.
fn type_args(f: &KtFile, c: &Cfg, n: u32, out: &mut Sink) {
    let tree = f.tree;
    let wrap = tree.children(n).filter(|&p| tree.k(p) == K::TypeProjection).filter_map(|p| tree.child(p, K::TypeReference)).filter_map(|r| tree.child(r, K::ModifierList)).any(|m| should_wrap(f, c, m));
    if !wrap {
        return;
    }
    for p in tree.children(n).filter(|&p| tree.k(p) == K::TypeProjection) {
        let Some(s) = first_tok(f, p) else { continue };
        let prev = leaf_before_tok(f, s);
        let bad = match prev {
            Some(l @ Leaf::Ws(..)) => !l.is_ws_with_newline(f),
            _ => true,
        };
        if bad {
            out.ktlint(f.tok(s).start - 1, "Expected newline");
        }
    }
    if let Some(gt) = own_toks(f, n).find(|&t| f.tok(t).kind == T::Gt) {
        let bad = match leaf_before_tok(f, gt) {
            Some(l @ Leaf::Ws(..)) => !l.is_ws_with_newline(f),
            _ => true,
        };
        if bad {
            out.ktlint(f.tok(gt).start, "Expected newline");
        }
    }
}
