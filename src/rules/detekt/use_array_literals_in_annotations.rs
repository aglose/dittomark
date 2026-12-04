//! detekt `UseArrayLiteralsInAnnotations` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UseArrayLiteralsInAnnotations.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseArrayLiteralsInAnnotations",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Array literals [...] should be preferred as they are more readable than `arrayOf(...)` expressions.";

/// `(this as? KtCallExpression)?.calleeExpression?.text in arrayOfFunctions`: the callee as
/// written, so neither `kotlin.arrayOf(…)` (a qualified expression) nor a parenthesised call.
fn is_array_of_call(f: &KtFile, e: u32) -> bool {
    if f.tree.k(e) != K::Call {
        return false;
    }
    let Some(callee) = f.tree.first_child(e) else { return false };
    let text = f.text(callee);
    if !text.ends_with(b"rrayOf") {
        return false;
    }
    matches!(
        text,
        b"arrayOf"
            | b"booleanArrayOf"
            | b"charArrayOf"
            | b"byteArrayOf"
            | b"shortArrayOf"
            | b"intArrayOf"
            | b"longArrayOf"
            | b"floatArrayOf"
            | b"doubleArrayOf"
            | b"ubyteArrayOf"
            | b"ushortArrayOf"
            | b"uintArrayOf"
            | b"ulongArrayOf"
    )
}

/// detekt's `visitAnnotationEntry` and `visitPrimaryConstructor` do not call `super`, so nothing
/// inside an annotation entry or a primary constructor is visited: not the annotations on a
/// constructor or on its parameters, nor an annotation written inside another one's arguments.
fn not_visited(f: &KtFile, n: u32) -> bool {
    f.tree.ancestor(n, &[K::AnnotationEntry, K::PrimaryConstructor]).is_some()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::AnnotationEntry, K::PrimaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::AnnotationEntry {
            // `annotationEntry.valueArguments`: the arguments in its parentheses.
            for arg in value_args(f, n) {
                if arg_expression(f, arg).map_or(false, |e| is_array_of_call(f, e)) && !not_visited(f, n) {
                    out.node(f, arg, MESSAGE);
                }
            }
            return;
        }
        // The primary constructor of an annotation class: its parameters' default values.
        let Some(class) = f.tree.parent_of(n) else { return };
        if f.tree.k(class) != K::Class || !f.has_modifier(class, Soft::Annotation) {
            return;
        }
        for param in value_params(f, n) {
            let Some(eq) = f.own_token(param, T::Eq) else { continue };
            let default = f.tree.children(param).find(|&c| f.tree.tok_start[c as usize] > eq && psi_expression(f.tree.k(c)));
            if let Some(d) = default {
                if is_array_of_call(f, d) && !not_visited(f, n) {
                    out.node(f, d, MESSAGE);
                }
            }
        }
    }
}

/// A node that is a `KtExpression` in PSI: what `psi::is_expression` lists, and every declaration.
fn psi_expression(k: K) -> bool {
    is_expression(k) || matches!(k, K::Class | K::ObjectDeclaration | K::Property | K::DestructuringDeclaration | K::TypeAlias)
}
