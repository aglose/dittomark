//! detekt `UselessPostfixExpression` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UselessPostfixExpression.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UselessPostfixExpression",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// A `++` or `--` postfix expression.
fn is_increment(f: &KtFile, n: u32) -> bool {
    f.tree.k(n) == K::Postfix && matches!(f.op_kind(n), T::PlusPlus | T::MinusMinus)
}

/// Whether detekt's visitor reaches a node: its `visitReturnExpression` and
/// `visitBinaryExpression` do not call super, so nothing inside a `return` or a binary expression
/// (an assignment is one) is visited.
fn is_visited(f: &KtFile, n: u32) -> bool {
    f.tree.ancestor(n, &[K::Return, K::Binary]).is_none()
}

/// Whether a class declares a property of this name, in its body or as a `val`/`var` parameter
/// of its primary constructor.
fn class_has_property(f: &KtFile, class: u32, name: &[u8]) -> bool {
    let tree = f.tree;
    if members(f, class).any(|m| tree.k(m) == K::Property && f.name(m) == Some(name)) {
        return true;
    }
    tree.child(class, K::PrimaryConstructor).map_or(false, |ctor| {
        value_params(f, ctor).any(|p| f.name(p) == Some(name) && (f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some()))
    })
}

/// detekt's `shouldBeReported`, for a postfix expression under the `return` at `ret`.
fn should_be_reported(f: &KtFile, postfix: u32, ret: u32) -> bool {
    let tree = f.tree;
    let Some(base) = tree.first_child(postfix) else { return false };
    let name = f.text(base);
    // Inside a function: reported if the function declares a property of that name anywhere
    // within it (a local variable, mostly).
    if let Some(fun) = tree.ancestor(postfix, &[K::Fun]) {
        return tree.descendants(fun).any(|d| tree.k(d) == K::Property && f.name(d) == Some(name));
    }
    // Elsewhere (an accessor, an initializer, a lambda of a property): reported unless the name
    // is one of `properties`. That is a field of the rule which `visitClass` overwrites and
    // nothing resets, so it holds the properties of the class visited last before this `return`,
    // whether or not the `return` is inside that class: the nearest class or enum entry that
    // starts before it. Before the file's first class it is empty.
    let last_class = (0..ret).rev().find(|&c| matches!(tree.k(c), K::Class | K::EnumEntry) && is_visited(f, c));
    !last_class.map_or(false, |c| class_has_property(f, c, name))
}

fn report(f: &KtFile, postfix: u32, out: &mut Sink) {
    out.node(f, postfix, format!("The result of the postfix expression: {} will not be used and is therefore useless.", f.text_str(postfix)));
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Return, K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The expression looked at: what a `return` returns, or the right side of a binary
        // expression. The candidates are that expression itself and its direct children
        // (`return i++ + 1`, `i = (i++)`, `return i++.toString()`), if they are `++` or `--`.
        let is_return = tree.k(n) == K::Return;
        let expr = if is_return { tree.children(n).find(|&c| tree.k(c) != K::LabelQualifier) } else { tree.children(n).nth(2) };
        let Some(expr) = expr else { return };
        if !is_increment(f, expr) && !tree.children(expr).any(|c| is_increment(f, c)) {
            return;
        }
        if !is_visited(f, n) {
            return;
        }
        // A binary expression: reported when its left side reads the same as what is incremented
        // (`i = i++`, but also `i == i++`).
        let left = if is_return { None } else { tree.first_child(n).map(|l| f.text(l)) };
        let check = |p: u32, out: &mut Sink| {
            let reported = match left {
                Some(left) => tree.first_child(p).map(|b| f.text(b)) == Some(left),
                None => should_be_reported(f, p, n),
            };
            if reported {
                report(f, p, out);
            }
        };
        if is_increment(f, expr) {
            check(expr, out);
        }
        for c in tree.children(expr) {
            if is_increment(f, c) {
                check(c, out);
            }
        }
    }
}
