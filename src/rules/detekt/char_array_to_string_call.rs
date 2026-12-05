//! detekt `CharArrayToStringCall` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/CharArrayToStringCall.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt looks at three things and reports each with the same message:
//!
//! - a qualified expression (`.` or `?.`) whose selector is a call and whose receiver has the type
//!   `kotlin.CharArray` (nullable or not: only the class counts) when the call resolves to
//!   `kotlin.Any.toString`; the finding is the whole qualified expression. (On a nullable receiver
//!   with `.` the call is the extension `kotlin.toString`, which is another function: no finding.)
//! - a binary expression whose type is `kotlin.String` and whose right operand has the type
//!   `kotlin.CharArray`: `s + chars`; the finding is the right operand;
//! - a string template entry, `$chars` or `${chars}`, whose expression has the type
//!   `kotlin.CharArray`; the finding is the expression.
//!
//! The questions for the resolver are the class of an expression's type (yes, no, unknown) and
//! which functions a call may mean. The rule reports on yes alone. Only the expressions that can
//! possibly pass are asked about: a selector named `toString`, and a binary expression of `+` or
//! an infix function name.

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CharArrayToStringCall",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Use `concatToString()` call instead of `toString()` call.";

fn is_class(cx: &mut Sem, e: u32, fq: &str) -> bool {
    // A Java type (`CharArray!`) is no class type for the Analysis API.
    matches!(cx.type_of(e), Ty::Class { fq: c, null, .. } if &*c == fq && null != Null::Platform)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified, K::SafeQualified, K::Binary, K::ShortTemplateEntry, K::LongTemplateEntry]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(n) {
            K::DotQualified | K::SafeQualified => {
                let Some((receiver, selector)) = qualified_parts(f, n) else { return };
                if f.tree.k(selector) != K::Call || callee_name(f, selector) != Some(b"toString") {
                    return;
                }
                let safe = f.tree.k(n) == K::SafeQualified;
                // A receiver smart cast to `CharArray` does not count here: the call resolves
                // on the declared type (`"$a"` and `"" + a` count it).
                let d = deparenthesize(f, receiver);
                let t = if matches!(f.tree.k(d), K::NameRef | K::This) { cx.plain_type(d) } else { cx.type_of(receiver) };
                match t {
                    Ty::Class { fq, null, .. } if &*fq == "kotlin.CharArray" => match null {
                        Null::NotNull => {}
                        // The extension `Any?.toString()` is the one a plain `.` calls on a nullable.
                        Null::Nullable if safe => {}
                        _ => return,
                    },
                    _ => return,
                }
                // A member wins over the extension `kotlin.toString`, which is also a candidate.
                let Ok(cands) = cx.call_cands(selector) else { return };
                let mut members = cands.iter().filter(|c| c.sig.member).peekable();
                if members.peek().is_none() || !members.all(|c| c.sig.kind == SigKind::Fun && &*c.sig.owner == "kotlin.Any" && &*c.sig.name == "toString") {
                    return;
                }
                out.node(f, n, MESSAGE);
            }
            K::Binary => {
                if !matches!(f.op_kind(n), T::Plus | T::Ident) {
                    return;
                }
                let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
                let (Some(_), Some(right)) = (kids.next(), kids.next()) else { return };
                if is_class(cx, right, "kotlin.CharArray") && is_class(cx, n, "kotlin.String") {
                    out.node(f, right, MESSAGE);
                }
            }
            _ => {
                let Some(e) = f.tree.first_child(n) else { return };
                if is_class(cx, e, "kotlin.CharArray") {
                    out.node(f, e, MESSAGE);
                }
            }
        }
    }
}
