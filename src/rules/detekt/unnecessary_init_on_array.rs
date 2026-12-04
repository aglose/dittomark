//! detekt `UnnecessaryInitOnArray` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/UnnecessaryInitOnArray.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryInitOnArray",
    origin: Origin::Detekt,
    set: "performance",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The texts of a lambda body that produce the default value of each array type, as detekt lists
/// them (its lists, not what Kotlin accepts: `0` is in `UShortArray`'s, `0.0` not in
/// `FloatArray`'s).
fn default_patterns(class_name: &[u8]) -> Option<&'static [&'static [u8]]> {
    Some(match class_name {
        b"IntArray" => &[b"0", b"0.toInt()"],
        b"UIntArray" => &[b"0u", b"0.toUInt()"],
        b"FloatArray" => &[b"0F", b"0.0F", b"0f", b"0.0f", b"0.toFloat()"],
        b"LongArray" => &[b"0L", b"0l", b"0.toLong()"],
        b"ULongArray" => &[b"0uL", b"0.toULong()"],
        b"ShortArray" => &[b"0.toShort()", b"0"],
        b"UShortArray" => &[b"0.toUShort()", b"0"],
        b"BooleanArray" => &[b"false"],
        b"ByteArray" => &[b"0.toByte()", b"0"],
        b"UByteArray" => &[b"0.toUByte()", b"0u"],
        b"DoubleArray" => &[b"0.0", b"0.toDouble()"],
        // The escape as written, or a NUL character between the quotes.
        b"CharArray" => &[b"'\\u0000'", b"'\x00'", b"0.toChar()"],
        _ => return None,
    })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = tree.first_child(n) else { return };
        if tree.k(callee) != K::NameRef {
            return;
        }
        let mut name = f.text(callee);
        if name.len() >= 2 && name[0] == b'`' {
            name = &name[1..name.len() - 1];
        }
        let Some(patterns) = default_patterns(name) else { return };

        // The first argument that is a bare lambda, in parentheses or trailing. A labelled or
        // annotated trailing lambda is not a `KtLambdaExpression` and is passed over.
        let mut lambda = None;
        'find: for c in tree.children(n) {
            match tree.k(c) {
                K::ValueArgumentList => {
                    for a in tree.children(c) {
                        if tree.k(a) == K::ValueArgument {
                            if let Some(e) = arg_expression(f, a).filter(|&e| tree.k(e) == K::Lambda) {
                                lambda = Some(e);
                                break 'find;
                            }
                        }
                    }
                }
                K::LambdaArgument => {
                    if let Some(e) = arg_expression(f, c).filter(|&e| tree.k(e) == K::Lambda) {
                        lambda = Some(e);
                        break 'find;
                    }
                }
                _ => {}
            }
        }
        let Some(lambda) = lambda else { return };
        let Some(body) = tree.child(lambda, K::FunctionLiteral).and_then(|fl| tree.child(fl, K::Block)) else { return };
        // More than one statement counts as a side effect; none leaves the (empty) body, which
        // matches no pattern.
        let mut statements = tree.children(body);
        let (Some(only), None) = (statements.next(), statements.next()) else { return };
        let text = f.text(only);
        if patterns.iter().any(|p| *p == text) {
            out.node(f, n, "Unnecessary lambda builder returning default value. Use constructor without lambda.");
        }
    }
}
