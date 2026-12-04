//! detekt `DestructuringDeclarationWithTooManyEntries` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DestructuringDeclarationWithTooManyEntries.kt
//! Default options: {"maxDestructuringEntries": 5}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DestructuringDeclarationWithTooManyEntries",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max_destructuring_entries: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max_destructuring_entries: 5 };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_destructuring_entries = cfg.int("maxDestructuringEntries", 5);
    }

    fn kinds(&self) -> &'static [K] {
        // Also the `(a, b)` of a lambda parameter and of a `for` loop, as in the compiler's tree.
        &[K::DestructuringDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Quirk: a destructuring declaration that is not local (a member of a class, or at the
        // top level of a file that is not a script) is a syntax error, and the Kotlin parser
        // puts its entries inside the error element. detekt then sees a declaration with no
        // entries and never reports it.
        let local = match tree.parent_of(n).map(|p| tree.k(p)) {
            Some(K::ClassBody) => false,
            Some(K::File) | None => f.path.ends_with(".kts"),
            _ => true,
        };
        if !local {
            return;
        }
        let entries = tree.children(n).filter(|&c| tree.k(c) == K::DestructuringEntry).count() as i64;
        if entries <= self.max_destructuring_entries {
            return;
        }
        let msg = format!("The destructuring declaration contains {} but only {} are allowed.", entries, self.max_destructuring_entries);
        out.at(n, start(f, n), msg);
    }
}

/// Where the compiler's tree starts the declaration (`Entity.from`).
///
/// A `val (a, b) = …` starts at its doc comment if it has one, but not at plain comments above
/// it: the Kotlin parser does not bind those to local variables ("they are likely commenting a
/// few statements below"). The `(a, b)` of a lambda parameter or a `for` loop is not a
/// declaration to the parser's comment binding at all and starts at its parenthesis.
fn start(f: &KtFile, n: u32) -> u32 {
    let first = f.span(n).0;
    if !matches!(f.first_tok(n).kind, T::Val | T::Var) && f.tree.child(n, K::ModifierList).is_none() {
        return first;
    }
    // The nearest doc comment between the previous token and the declaration.
    let t = f.tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    comments[..hi].iter().rev().take_while(|c| c.start >= prev_end).find(|c| c.kind == CommentKind::KDoc).map_or(first, |c| c.start)
}
