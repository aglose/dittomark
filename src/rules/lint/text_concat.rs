//! lint's `TextConcatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TextConcatDetector.kt`.
//! Issues:
//! - TextConcatSpace: Missing space in text concatenation? (kotlin-syntactic)
//!
//! Kotlin only (lintel does not parse Java). lint visits every `UBinaryExpression` with `+` and
//! every `UPolyadicExpression` with `+`; in Kotlin the latter is a string template of two or more
//! entries (`KotlinStringTemplateUPolyadicExpression`, whose operands are the entries). For each
//! pair of neighbouring operands it takes the string text closest to the `+` on either side, and
//! reports when the left one ends with a word after a space, the right one starts with a letter,
//! and a line break lies between them.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TEXT_CONCAT_SPACE: RuleMeta = RuleMeta {
    id: "TextConcatSpace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TEXT_CONCAT_SPACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary, K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Binary {
            // `visitBinaryExpression`, operator `PLUS` (not `+=`, not an infix `plus`).
            if f.op_kind(n) != T::Plus {
                return;
            }
            let (Some(lhs), Some(rhs)) = (f.tree.first_child(n), f.tree.last_child(n)) else { return };
            check(f, n, lhs, rhs, out);
        } else {
            // `visitPolyadicExpression` on a string template: UAST turns a template of one entry
            // into that entry alone, so only templates of two or more entries are polyadic.
            // An operand is the entry, or for `${…}` the expression inside it.
            let operand = |e: u32| if f.tree.k(e) == K::LongTemplateEntry { f.tree.first_child(e) } else { Some(e) };
            let mut kids = f.tree.children(n);
            let Some(mut prev) = kids.next() else { return };
            for next in kids {
                if let (Some(l), Some(r)) = (operand(prev), operand(next)) {
                    check(f, n, l, r, out);
                }
                prev = next;
            }
        }
    }
}

/// `check(context, node, lhs, rhs)`: the operands' source PSI are the nodes themselves.
fn check(f: &KtFile, node: u32, lhs: u32, rhs: u32, out: &mut Sink) {
    let Some((ls, le)) = find_string(f, lhs, false) else { return };
    let left = &f.src[ls as usize..le as usize];
    // `leftString.last().isLetter()`, on the last UTF-16 unit (a surrogate is not a letter).
    match last_char(left) {
        Some(c) if (c as u32) <= 0xFFFF && java::is_letter(c) => {}
        _ => return,
    }
    // The last word must follow a space, so "The end.\n\n" does not count.
    let Ok(left_str) = std::str::from_utf8(left) else { return };
    let mut word_start = left_str.len();
    for (i, c) in left_str.char_indices().rev() {
        if (c as u32) <= 0xFFFF && java::is_letter_or_digit(c) {
            word_start = i;
        } else {
            break;
        }
    }
    if word_start == 0 || left[word_start - 1] != b' ' {
        return;
    }
    let Some((rs, re)) = find_string(f, rhs, true) else { return };
    let right = &f.src[rs as usize..re as usize];
    match first_char(right) {
        Some(c) if (c as u32) <= 0xFFFF && java::is_letter(c) => {}
        _ => return,
    }
    // `leftWords.size < 2` cannot hold: the text has a space before its last word.
    if !different_lines(f, le, rs) {
        return;
    }
    let Ok(right_str) = std::str::from_utf8(right) else { return };
    let last_word = left_str.rsplit(' ').next().unwrap_or("");
    let first_word = right_str.split(' ').next().unwrap_or("");
    out.report(
        &TEXT_CONCAT_SPACE,
        node,
        rs,
        format!(
            "Missing space between \"{last_word}\" on the previous line and \"{first_word}\" here? Resulting string is \"{last_word}{first_word}\"."
        ),
    );
}

/// `findString(PsiElement, biasLeft)`: the literal string entry nearest the `+`, as a byte range.
fn find_string(f: &KtFile, n: u32, bias_left: bool) -> Option<(u32, u32)> {
    match f.tree.k(n) {
        K::Parenthesized => find_string(f, f.tree.first_child(n)?, bias_left),
        K::LiteralStringEntry => Some(segment(f, n, bias_left)),
        K::Binary => {
            if f.op_kind(n) != T::Plus {
                return None;
            }
            let follow = if bias_left { f.tree.first_child(n)? } else { f.tree.last_child(n)? };
            find_string(f, follow, bias_left)
        }
        K::StringTemplate => {
            let entry = if bias_left { f.tree.first_child(n)? } else { f.tree.last_child(n)? };
            if f.tree.k(entry) == K::LiteralStringEntry {
                Some(segment(f, entry, bias_left))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// The part of a literal entry that is one `KtLiteralStringTemplateEntry` in the compiler's tree:
/// the first (`first`) or the last. Workaround for a difference in lintel's tree: in a raw string
/// the Kotlin lexer ends a `REGULAR_STRING_PART` at every line break and backslash, each of which
/// is an entry of its own, while lintel keeps them in one entry. (Lone `$` and `"` are already
/// split as in the compiler.) Pairs of operands inside one lintel entry never report, since one
/// side of each is a line break or a backslash, so only the outer pieces matter.
fn segment(f: &KtFile, entry: u32, first: bool) -> (u32, u32) {
    let (s, e) = f.span(entry);
    let raw = f.tree.parent_of(entry).map_or(false, |t| f.text(t).starts_with(b"\"\"\""));
    if !raw {
        return (s, e);
    }
    let text = &f.src[s as usize..e as usize];
    let split = |b: &u8| *b == b'\n' || *b == b'\\';
    if first {
        match text.iter().position(split) {
            Some(0) => (s, s + 1),
            Some(i) => (s, s + i as u32),
            None => (s, e),
        }
    } else {
        match text.iter().rposition(split) {
            Some(i) if i + 1 == text.len() => (e - 1, e),
            Some(i) => (s + i as u32 + 1, e),
            None => (s, e),
        }
    }
}

/// `differentLines`: whether white space with a line break lies between the two (comments and
/// string contents are not white space; neither can lie between two neighbouring operands' ends
/// except comments, which are skipped).
fn different_lines(f: &KtFile, from: u32, to: u32) -> bool {
    let comments = &f.lexed.comments;
    let mut ci = comments.partition_point(|c| c.end <= from);
    let mut i = from;
    while i < to {
        if ci < comments.len() && comments[ci].start <= i {
            i = comments[ci].end.max(i + 1);
            ci += 1;
            continue;
        }
        if f.src[i as usize] == b'\n' {
            return true;
        }
        i += 1;
    }
    false
}

fn last_char(b: &[u8]) -> Option<char> {
    std::str::from_utf8(b).ok()?.chars().next_back()
}

fn first_char(b: &[u8]) -> Option<char> {
    std::str::from_utf8(b).ok()?.chars().next()
}
