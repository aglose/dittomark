//! Androidx test uiautomator lint (UiAutomatorIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `test/uiautomator/uiautomator-lint` (`AccessibilityNodeInfoGetTextDetector`),
//! checked against uiautomator 2.4.1's `lint.jar`.
//! Issues:
//! - DontUseAccessibilityNodeInfoGetText: Do not use AccessibilityNodeInfo#getText in a UiAutomatorTestScope. (kotlin-semantic)
//!
//! Looks inside the last argument lambda of every resolved `onView`, `onViews`, or `onViewOrNull`
//! call for a `text` property read (not a `text()` call) whose receiver — explicit (`recv.text` /
//! `recv?.text`) or implicit (`text` resolving to a member of `AccessibilityNodeInfo`) — has
//! simple class name `AccessibilityNodeInfo`.

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{ty, Level, Local, SigKind};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static DONT_USE_ACCESSIBILITY_NODE_INFO_GET_TEXT: RuleMeta = RuleMeta {
    id: "DontUseAccessibilityNodeInfoGetText",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DONT_USE_ACCESSIBILITY_NODE_INFO_GET_TEXT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "Do not use AccessibilityNodeInfo#getText in a UiAutomatorTestScope.";

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&DONT_USE_ACCESSIBILITY_NODE_INFO_GET_TEXT) {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        for call in 0..tree.len() {
            if tree.k(call) != K::Call {
                continue;
            }
            let Some(raw) = callee_name(f, call) else { continue };
            let name = unquote(raw);
            if !matches!(name, b"onView" | b"onViews" | b"onViewOrNull") {
                continue;
            }
            let Some(lambda) = last_arg_lambda(f, call) else { continue };
            // UAST's `visitMethodCall` only fires when the call resolves to a method.
            if cx.callees(call).is_err() {
                continue;
            }
            let Some(body) = tree
                .child(lambda, K::FunctionLiteral)
                .and_then(|fl| tree.child(fl, K::Block))
                .or_else(|| tree.child(lambda, K::Block))
            else {
                continue;
            };
            scan_lambda_body(cx, body, out);
        }
    }
}

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

fn is_accessibility_node_info_fq(fq: &str) -> bool {
    fq.rsplit('.').next() == Some("AccessibilityNodeInfo")
}

/// The last value argument of `call` if it is a `K::Lambda` (either a trailing lambda argument
/// or the final parenthesized argument).
fn last_arg_lambda(f: &KtFile, call: u32) -> Option<u32> {
    let tree = f.tree;
    if let Some(la) = tree.children(call).filter(|&c| tree.k(c) == K::LambdaArgument).last() {
        return tree.child(la, K::Lambda);
    }
    let last_arg = value_args(f, call).last()?;
    let expr = deparenthesize(f, arg_expression(f, last_arg)?);
    (tree.k(expr) == K::Lambda).then_some(expr)
}

fn scan_lambda_body(cx: &mut Typed, body: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    for n in tree.descendants(body) {
        if tree.k(n) != K::NameRef || unquote(f.text(n)) != b"text" {
            continue;
        }
        let Some(parent) = tree.parent_of(n) else { continue };
        let pk = tree.k(parent);
        // Skip method calls `text()` / `recv.text()`, named arguments, callable refs, labels, types.
        if pk == K::Call && tree.first_child(parent) == Some(n) {
            continue;
        }
        if matches!(pk, K::ValueArgumentName | K::CallableRef | K::LabelQualifier | K::UserType) {
            continue;
        }
        let hit = if matches!(pk, K::DotQualified | K::SafeQualified) && tree.last_child(parent) == Some(n) {
            let Some(recv) = tree.first_child(parent).filter(|&r| r != n) else { continue };
            qualified_text_is_accessibility_node_info(cx, recv)
        } else {
            implicit_text_is_accessibility_node_info(cx, n)
        };
        if hit {
            out.report(&DONT_USE_ACCESSIBILITY_NODE_INFO_GET_TEXT, n, f.span(n).0, MSG);
        }
    }
}

fn qualified_text_is_accessibility_node_info(cx: &mut Typed, recv: u32) -> bool {
    let rty = cx.sem.type_of(recv);
    if ty::fq_of(&rty).is_some_and(is_accessibility_node_info_fq) {
        return true;
    }
    // `TextPropertyVisitor.visitSimpleNameReferenceExpression` also visits the selector of a
    // qualified reference and checks `resolved.containingClass`, so subclasses inheriting
    // `AccessibilityNodeInfo.getText()` are also flagged.
    let (mems, _) = cx.sem.members(&rty, "text");
    if let Some(m) = mems.iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()) {
        return is_accessibility_node_info_fq(&m.sig.owner);
    }
    let (gmems, _) = cx.sem.members(&rty, "getText");
    if let Some(m) = gmems.iter().find(|m| m.sig.kind == SigKind::Fun && m.sig.params.is_empty() && m.sig.recv.is_none()) {
        return is_accessibility_node_info_fq(&m.sig.owner);
    }
    false
}

/// Reproduces `TextPropertyVisitor.getImplicitReceiverType(node, evaluator)`: resolves an
/// unqualified `text` reference and checks whether its containing class is `AccessibilityNodeInfo`.
fn implicit_text_is_accessibility_node_info(cx: &mut Typed, n: u32) -> bool {
    match cx.sem.resolve_value(n, b"text") {
        Val::Member(m) => return is_accessibility_node_info_fq(&m.sig.owner),
        Val::Local(_) | Val::NodeMember(_) | Val::Top(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => return false,
        Val::Unknown(_) => {}
    }
    // Check synthetic Java getter `getText()` on enclosing implicit receivers (e.g. lambda
    // `AccessibilityNodeInfo.() -> Boolean` where `text` maps to `AccessibilityNodeInfo.getText()`).
    let mut cur = cx.sem.cursor(n);
    while let Some(level) = cx.sem.next_level(&mut cur, b"text") {
        match level {
            Level::Locals(ls) => {
                if ls.iter().any(|l| matches!(l, Local::Var(_) | Local::CtorParam(_) | Local::It(_) | Local::Field)) {
                    return false;
                }
            }
            Level::Recv(r) => {
                let (mems, nodes, _) = cx.sem.recv_members(&r, b"text");
                if nodes.iter().any(|&c| cx.f.tree.k(c) != K::Fun) {
                    return false;
                }
                if let Some(m) = mems.iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()) {
                    return is_accessibility_node_info_fq(&m.sig.owner);
                }
                let (gmems, _, _) = cx.sem.recv_members(&r, b"getText");
                if let Some(m) = gmems.iter().find(|m| m.sig.kind == SigKind::Fun && m.sig.params.is_empty() && m.sig.recv.is_none()) {
                    return is_accessibility_node_info_fq(&m.sig.owner);
                }
            }
            Level::File | Level::Unknown(_) => break,
        }
    }
    false
}
