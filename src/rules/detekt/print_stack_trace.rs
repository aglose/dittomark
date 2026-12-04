//! detekt `PrintStackTrace` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/PrintStackTrace.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PrintStackTrace",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Do not print a stack trace. These debug statements should be removed or replaced with a logger.";

/// The name reference `r` for which `r.nextSibling?.nextSibling` is this call, in the compiler's
/// tree, where whitespace, comments and punctuation are siblings too: exactly one element lies
/// between the two.
///
/// Quirk: that is `e.printStackTrace()` and `e?.printStackTrace()` written without a space or a
/// line break around the dot (`e\n.printStackTrace()` is not reported), and it is also every
/// other place where a name, one element and a call are neighbours: `e+printStackTrace()` (the
/// operator is the element between), and in a block the statement `e` followed by the statement
/// `printStackTrace()` on the next line (the whitespace is) or after a `;`, and
/// `a[e,printStackTrace()]`.
fn name_two_siblings_before(f: &KtFile, call: u32) -> Option<u32> {
    let tree = f.tree;
    let parent = tree.parent_of(call)?;
    let pk = tree.k(parent);
    if !matches!(pk, K::DotQualified | K::SafeQualified | K::Binary | K::Block | K::Indices | K::CollectionLiteral) {
        return None;
    }
    // The siblings before the call: the last and the one before it.
    let (mut prev, mut prev2) = (None, None);
    for c in tree.children(parent) {
        if c == call {
            break;
        }
        prev2 = prev;
        prev = Some(c);
    }
    let prev = prev?;
    let start = f.span(call).0;
    if pk == K::Binary {
        // name, operator, call: nothing between them.
        let name = prev2?;
        let ok = tree.k(prev) == K::OperationRef && tree.k(name) == K::NameRef && f.span(name).1 == f.span(prev).0 && f.span(prev).1 == start;
        return if ok { Some(name) } else { None };
    }
    if tree.k(prev) != K::NameRef {
        return None;
    }
    let between = &f.src[f.span(prev).1 as usize..start as usize];
    let one_element = match pk {
        K::DotQualified => between == b".",
        K::SafeQualified => between == b"?.",
        K::Block => between == b";" || (!between.is_empty() && between.iter().all(|b| b.is_ascii_whitespace())),
        _ => between == b",",
    };
    if one_element {
        Some(prev)
    } else {
        None
    }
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
        let text = f.text(n);
        if text.starts_with(b"dumpStack") {
            // `getCallNameExpression()?.getReceiverExpression()`: the receiver of the qualified
            // expression this call is the selector of.
            let Some(callee) = tree.first_child(n) else { return };
            if tree.k(callee) != K::NameRef || f.text(callee) != b"dumpStack" {
                return;
            }
            let Some(parent) = tree.parent_of(n) else { return };
            if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) {
                return;
            }
            match tree.first_child(parent) {
                Some(receiver) if receiver != n && f.text(receiver) == b"Thread" => out.node(f, n, MSG),
                _ => {}
            }
        } else if text.starts_with(b"printStackTrace(") {
            let Some(name) = name_two_siblings_before(f, n) else { return };
            // Each catch clause looks at every name in its body, so a name is reported once for
            // each enclosing catch clause whose parameter it names.
            let name_text = f.text(name);
            let mut child = name;
            let mut cur = tree.parent_of(name);
            while let Some(a) = cur {
                if tree.k(a) == K::Catch && tree.k(child) == K::Block {
                    if let Some(list) = tree.child(a, K::ValueParameterList) {
                        let mut params = tree.children(list).filter(|&p| tree.k(p) == K::ValueParameter);
                        if let (Some(param), None) = (params.next(), params.next()) {
                            if f.name(param) == Some(name_text) {
                                out.node(f, name, MSG);
                            }
                        }
                    }
                }
                child = a;
                cur = tree.parent_of(a);
            }
        }
    }
}
