//! detekt `MayBeConstant` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/MayBeConstant.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MayBeConstant",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["MayBeConst"],
};

#[derive(Default)]
pub struct Rule;

/// A `KtObjectDeclaration` that the rule's visitor reaches: `visitObjectDeclaration` returns
/// without descending for an object literal.
fn is_object_literal(f: &KtFile, object: u32) -> bool {
    f.tree.parent_of(object).map_or(false, |p| f.tree.k(p) == K::ObjectLiteral)
}

/// Whether `declarations.filterIsInstance<KtProperty>().filter { it.isConstant() }` of a file or
/// an object has a property with this name.
fn has_const_named(f: &KtFile, container: u32, name: &[u8]) -> bool {
    f.tree.children(container).any(|c| f.tree.k(c) == K::Property && f.has_modifier(c, Soft::Const) && f.name(c) == Some(name))
}

impl Rule {
    /// `topLevelConstants.contains(text) || companionObjectConstants.contains(text)`, for the
    /// state those two sets are in when detekt looks at `property`.
    fn is_known_constant(&self, f: &KtFile, property: u32, text: &[u8]) -> bool {
        let tree = f.tree;
        // Every top-level `const val` of the file, wherever it is declared.
        if has_const_named(f, 0, text) {
            return true;
        }
        // The objects around the property each added their `const val`s to one shared set on
        // the way in. An object takes its names out of the set again on the way out, whoever
        // put them there: a name is still in the set if an enclosing object added it and no
        // object visited since then (one that was entered after it and left before detekt
        // judged this property) had a constant of that name too.
        let mut a = tree.parent_of(property);
        while let Some(object) = a {
            a = tree.parent_of(object);
            if tree.k(object) != K::ObjectDeclaration {
                continue;
            }
            let Some(body) = tree.child(object, K::ClassBody) else { continue };
            if !has_const_named(f, body, text) {
                continue;
            }
            let removed = (object + 1..tree.end[property as usize]).any(|d| {
                tree.k(d) == K::ObjectDeclaration
                    && !(d < property && tree.end[d as usize] > property)
                    && !is_object_literal(f, d)
                    && tree.ancestor(d, &[K::ObjectLiteral]).is_none()
                    && tree.child(d, K::ClassBody).map_or(false, |b| has_const_named(f, b, text))
            });
            if !removed {
                return true;
            }
        }
        false
    }

    /// `KtExpression.isConstantExpression()`.
    fn is_constant_expression(&self, f: &KtFile, property: u32, e: u32) -> bool {
        let tree = f.tree;
        match tree.k(e) {
            // A string without `$name` or `${…}` in it (escapes are fine).
            K::StringTemplate => {
                if !tree.children(e).any(|c| matches!(tree.k(c), K::ShortTemplateEntry | K::LongTemplateEntry)) {
                    return true;
                }
            }
            K::BoolConst | K::IntConst | K::CharConst | K::FloatConst => return true,
            _ => {}
        }
        if self.is_known_constant(f, property, f.text(e)) {
            return true;
        }
        match tree.k(e) {
            // `+ - * / %` of two constant expressions. Not a unary minus: `-1` is no constant
            // to this rule.
            K::Binary => {
                if !matches!(f.op_kind(e), T::Plus | T::Minus | T::Mul | T::Div | T::Perc) {
                    return false;
                }
                let mut kids = tree.children(e);
                let (Some(left), Some(_op), Some(right)) = (kids.next(), kids.next(), kids.next()) else { return false };
                self.is_constant_expression(f, property, left) && self.is_constant_expression(f, property, right)
            }
            K::Parenthesized => tree.first_child(e).map_or(false, |inner| self.is_constant_expression(f, property, inner)),
            _ => false,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `isInObject()`, which despite its name asks for the opposite: the property must be
        // top-level or directly in an object (companion or not). That also rules out locals.
        let Some(parent) = tree.parent_of(n) else { return };
        match tree.k(parent) {
            // In a script nothing is top-level: the declarations are inside the `KtScript`.
            K::File => {
                if f.path.ends_with(".kts") {
                    return;
                }
            }
            K::ClassBody => {
                let Some(owner) = tree.parent_of(parent) else { return };
                if tree.k(owner) != K::ObjectDeclaration {
                    return;
                }
                // detekt never looks inside an object literal.
                if tree.ancestor(parent, &[K::ObjectLiteral]).is_some() {
                    return;
                }
            }
            _ => return,
        }
        // `cannotBeConstant()`.
        if f.own_token(n, T::Var).is_some() {
            return;
        }
        let mut initializer = None;
        let mut after_eq = false;
        let eq = f.own_token(n, T::Eq);
        for c in tree.children(n) {
            match tree.k(c) {
                K::ModifierList => {
                    if f.modifier_list_has(c, Soft::Const) || f.modifier_list_has(c, Soft::Actual) || f.modifier_list_has(c, Soft::Override) {
                        return;
                    }
                    // `isJvmField()`, which again is not what its name says: a property with
                    // annotations is left alone unless one of them reads exactly `@JvmField`.
                    let mut annotated = false;
                    let mut jvm_field = false;
                    for a in tree.descendants(c) {
                        if tree.k(a) == K::AnnotationEntry {
                            annotated = true;
                            jvm_field |= f.text(a) == b"@JvmField";
                        }
                    }
                    if annotated && !jvm_field {
                        return;
                    }
                }
                // `getter != null`.
                K::PropertyAccessor => {
                    if f.tok(tree.tok_start[c as usize] + accessor_keyword_offset(f, c)).soft() == Soft::Get {
                        return;
                    }
                }
                k => {
                    if !after_eq {
                        after_eq = eq.map_or(false, |eq| tree.tok_start[c as usize] > eq);
                    }
                    if after_eq && initializer.is_none() && is_expression(k) {
                        initializer = Some(c);
                    }
                }
            }
        }
        let Some(initializer) = initializer else { return };
        // A bare `get` on the line after the initializer is the property's getter (`getter !=
        // null`), but lintel's parser leaves it outside the property, as a name on its own.
        // Among declarations a lone name can be nothing else, so reading it as the getter is
        // exact.
        let after = tree.end[n as usize];
        if after < tree.end[parent as usize] && tree.k(after) == K::NameRef && f.text(after) == b"get" {
            return;
        }
        if self.is_constant_expression(f, n, initializer) {
            // `nameAsSafeName`: the name without backticks.
            let name = f.name(n).map_or("<no name provided>", |b| std::str::from_utf8(b).unwrap_or(""));
            out.name(f, n, format!("{name} can be a `const val`."));
        }
    }
}

/// How many tokens into a property accessor its `get` / `set` keyword is: after its modifiers.
fn accessor_keyword_offset(f: &KtFile, accessor: u32) -> u32 {
    match f.tree.child(accessor, K::ModifierList) {
        Some(list) => f.tree.tok_end[list as usize] - f.tree.tok_start[accessor as usize],
        None => 0,
    }
}
