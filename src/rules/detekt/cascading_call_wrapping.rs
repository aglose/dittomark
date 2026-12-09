//! detekt `CascadingCallWrapping` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/CascadingCallWrapping.kt
//! Default options: {"includeElvis": true}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CascadingCallWrapping",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    include_elvis: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { include_elvis: true };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The two sides of a chain link: receiver and selector of `a.b` / `a?.b`, left and right of
/// `a ?: b`.
#[inline]
fn sides(f: &KtFile, n: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    match tree.k(n) {
        K::DotQualified | K::SafeQualified => qualified_parts(f, n),
        K::Binary if f.op_kind(n) == T::Elvis => {
            let mut kids = tree.children(n);
            let left = kids.next()?;
            let right = kids.nth(1)?;
            Some((left, right))
        }
        _ => None,
    }
}

/// detekt's `containsNewline`: a line break between the two sides (a comment there counts).
#[inline]
fn contains_newline(f: &KtFile, lhs: u32, rhs: u32) -> bool {
    let (from, to) = (f.span(lhs).1 as usize, f.span(rhs).0 as usize);
    from < to && f.src[from..to].contains(&b'\n')
}

/// detekt's `containsNewline` on a receiver: only a qualified expression can have one.
#[inline]
fn qualified_contains_newline(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified) && qualified_parts(f, n).map_or(false, |(lhs, rhs)| contains_newline(f, lhs, rhs))
}

/// A package or import directive: its name is a chain of qualified expressions in the
/// compiler's tree (`a.b.c` is `(a.b).c`), which detekt checks like any other, so
///
/// ```kotlin
/// import kotlin
///     .collections.List
/// ```
///
/// is reported at `List`. greenlight's tree has no nodes inside a directive; its tokens say the same.
fn directive(f: &KtFile, n: u32, out: &mut Sink) {
    let range = f.tok_range(n);
    // After the keyword: a name, then `.name` for as long as there is one. `.*` and `as` end
    // the name; so does a line break after a dot, which the Kotlin parser does not allow.
    let mut t = range.start + 1;
    if t >= range.end || f.tok(t).kind != T::Ident {
        return;
    }
    let mut prev = f.tok(t);
    // Whether the link before this one has a line break in it: the receiver was wrapped.
    let mut receiver_wrapped = false;
    while t + 2 < range.end && f.tok(t + 1).kind == T::Dot && f.tok(t + 2).kind == T::Ident && !f.tok(t + 2).nl_before() {
        t += 2;
        let name = f.tok(t);
        let wrapped = f.src[prev.end as usize..name.start as usize].contains(&b'\n');
        if receiver_wrapped && !wrapped {
            let text = std::str::from_utf8(name.text(f.src)).unwrap_or("");
            out.at(n, name.start, format!("Chained call `{}` should be wrapped to a new line since preceding calls were.", text));
            out.sig_span(name.start, name.end);
        }
        receiver_wrapped = wrapped;
        prev = name;
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.include_elvis = cfg.bool("includeElvis", true);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::DotQualified, K::SafeQualified, K::Binary, K::PackageDirective, K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if matches!(tree.k(n), K::PackageDirective | K::ImportDirective) {
            return directive(f, n, out);
        }
        let elvis = tree.k(n) == K::Binary;
        if elvis && !self.include_elvis {
            return;
        }
        let Some((lhs, rhs)) = sides(f, n) else { return };
        // The receiver was wrapped: it is a qualified expression with a line break before its
        // selector, possibly under a unary operator (`a\n.b()!!.c()`). Parentheses, labels and
        // other binary expressions are not looked through.
        let receiver_wrapped = match tree.k(lhs) {
            K::DotQualified | K::SafeQualified => qualified_contains_newline(f, lhs),
            K::Postfix => tree.first_child(lhs).map_or(false, |base| qualified_contains_newline(f, base)),
            K::Prefix => tree.children(lhs).find(|&c| tree.k(c) != K::OperationRef).map_or(false, |base| qualified_contains_newline(f, base)),
            _ => false,
        };
        if !receiver_wrapped || contains_newline(f, lhs, rhs) {
            return;
        }
        let msg = format!("Chained call `{}` should be wrapped to a new line since preceding calls were.", f.text_str(rhs));
        if elvis {
            // At the `?:`.
            match tree.child(n, K::OperationRef) {
                Some(op) => out.at(n, f.span(op).0, msg),
                None => out.node(f, n, msg),
            }
        } else {
            // At the selector. detekt gives the selector to `Entity.from`, so that is the
            // element suppression starts from.
            out.node(f, rhs, msg);
        }
    }
}
