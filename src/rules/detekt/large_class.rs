//! detekt `LargeClass` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/LargeClass.kt
//! Default options: {"allowedLines": 600}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LargeClass",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_lines: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_lines: 600 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Counts distinct lines, given places in source order.
struct Lines<'a> {
    starts: &'a [u32],
    /// The last line counted (1-based; 0 before any).
    last: usize,
    count: i64,
}

impl Lines<'_> {
    /// Count the lines from the one `lo` is on to the one `hi` is on.
    #[inline]
    fn add(&mut self, lo: u32, hi: u32) {
        // `starts[last]` is where the line after the last counted one begins.
        if self.last < self.starts.len() && hi < self.starts[self.last] {
            return;
        }
        let first = self.starts.partition_point(|&s| s <= lo).max(self.last + 1);
        let last = self.starts.partition_point(|&s| s <= hi);
        if last >= first {
            self.count += (last - first + 1) as i64;
            self.last = last;
        }
    }
}

/// detekt's `linesOfCode()` of a class: the number of distinct lines on which a leaf of its
/// PSI tree starts, not counting whitespace and comments. Three things make it more than "the
/// lines with code on them":
///
/// - The compiler's lexer ends a string part at every line break of a raw string and makes the
///   line break a part of its own, so every line a raw string runs over has a leaf, blank ones
///   included. lintel's `StrPart` runs over the line breaks; it counts for each line it touches.
/// - detekt means to skip doc comments, but lists the classes to skip by exact class and
///   `KDocImpl` is not among them (`KDocSection`, its content, is). So the `/**` and the `*/` of
///   every doc comment inside the class are leaves like any other: a one-line doc comment makes
///   its line a line of code, a longer one its first and last lines. That includes the class's
///   own doc comment, which in PSI is inside the class.
/// - An enum entry's PSI element runs to the `,` after it, or for the last entry the `;`
///   (see `psi_range`).
fn lines_of_code(f: &KtFile, n: u32) -> i64 {
    let (from, toks) = psi_range(f, n);
    let comments = &f.lexed.comments;
    let mut c = comments.partition_point(|c| c.start < from);
    let mut lines = Lines { starts: &f.lexed.line_starts, last: 0, count: 0 };
    for t in toks {
        let tok = f.tok(t);
        if tok.kind == T::Eof {
            break;
        }
        while c < comments.len() && comments[c].start < tok.start {
            let comment = &comments[c];
            if comment.kind == CommentKind::KDoc {
                lines.add(comment.start, comment.start);
                lines.add(comment.end - 1, comment.end - 1);
            }
            c += 1;
        }
        let last = if tok.kind == T::StrPart && tok.end > tok.start { tok.end - 1 } else { tok.start };
        lines.add(tok.start, last);
    }
    lines.count
}

/// Where the PSI element of a class, object or enum entry starts: at its doc comment, if it
/// has one. The object of an object literal is an expression, and no comment belongs to it.
fn psi_class_start(f: &KtFile, n: u32) -> u32 {
    let literal = f.tree.parent_of(n).map_or(false, |p| f.tree.k(p) == K::ObjectLiteral);
    if literal {
        f.span(n).0
    } else {
        psi_start(f, n)
    }
}

/// What the PSI element of a class, object or enum entry covers: the offset it starts at and
/// its tokens.
fn psi_range(f: &KtFile, n: u32) -> (u32, std::ops::Range<u32>) {
    let mut toks = f.tok_range(n);
    if f.tree.k(n) == K::EnumEntry {
        // The compiler's parser takes the `,` after an entry into the entry, and then the `;`
        // that ends the entries, with or without a comma before it (`B;` and `B, ;`). lintel's
        // `EnumEntry` stops before both.
        if f.tok(toks.end).kind == T::Comma {
            toks.end += 1;
        }
        if f.tok(toks.end).kind == T::Semi {
            toks.end += 1;
        }
    }
    (psi_class_start(f, n), toks)
}

/// `KtClassOrObject`: a class or interface, an object (the one inside an object literal too),
/// or an enum entry.
#[inline]
fn is_class_or_object(k: K) -> bool {
    matches!(k, K::Class | K::ObjectDeclaration | K::EnumEntry)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_lines = cfg.int("allowedLines", 600);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // No class has more lines of code than lines. Its doc comment can add two, the `,`
        // and the `;` after an enum entry one each; the rest is its tokens' lines.
        if (line_span(f, n) as i64) + 4 <= self.allowed_lines {
            return;
        }
        // detekt records each class's lines of code and, when the visit of a class is over,
        // takes off the recorded numbers of every class inside it, at any depth, which by then
        // have had the same done to them. That comes to: the lines of the class, less the lines
        // of the classes directly inside it (in its body, in its functions, object literals,
        // enum entries). A line a class shares with a class inside it is taken off, so it can
        // count for neither; two inner classes on one line take it off twice.
        let mut lines = lines_of_code(f, n);
        if lines <= self.allowed_lines {
            return;
        }
        let end = tree.end[n as usize];
        let mut d = n + 1;
        while d < end {
            if is_class_or_object(tree.k(d)) {
                lines -= lines_of_code(f, d);
                d = tree.end[d as usize];
            } else {
                d += 1;
            }
        }
        if lines > self.allowed_lines {
            // `KtObjectDeclaration.getName()` answers "Companion" for a companion without a
            // name; an anonymous object has none, and Kotlin prints that as "null".
            let name = match f.name(n) {
                Some(name) => String::from_utf8_lossy(name),
                None if tree.k(n) == K::ObjectDeclaration && is_companion(f, n) => "Companion".into(),
                None => "null".into(),
            };
            let msg = format!("Class {name} is too large. Consider splitting it into smaller pieces.");
            // `Entity.atName`: the name, or without one the start of the declaration.
            match f.name_node(n) {
                Some(_) => out.name(f, n, msg),
                None => out.at(n, psi_class_start(f, n), msg),
            }
        }
    }
}
