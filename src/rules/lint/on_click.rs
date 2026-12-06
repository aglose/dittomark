//! lint's `OnClickDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/OnClickDetector.java`.
//! Issues:
//! - OnClick: `onClick` method does not exist (xml + kotlin-semantic)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::stub::{receiver_and_type, DeclKind};
use crate::sem::ty::Ty;
use std::collections::BTreeMap;

pub const IMPLEMENTED: bool = true;

pub static ON_CLICK: RuleMeta = RuleMeta {
    id: "OnClick",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ON_CLICK];

pub static UNPORTED: &[(&str, &str)] = &[];

/// Fact tags for cross-file checking in `finish`.
const ONCLICK_ATTR: u16 = 1;
const ONCLICK_METHOD: u16 = 2;

const FLAG_NON_PUBLIC: u64 = 1 << 0;
const FLAG_STATIC: u64 = 1 << 1;

#[derive(Default)]
pub struct Check;

fn is_java_keyword(s: &str) -> bool {
    matches!(
        s,
        "abstract"
            | "assert"
            | "boolean"
            | "break"
            | "byte"
            | "case"
            | "catch"
            | "char"
            | "class"
            | "const"
            | "continue"
            | "default"
            | "do"
            | "double"
            | "else"
            | "enum"
            | "extends"
            | "false"
            | "final"
            | "finally"
            | "float"
            | "for"
            | "goto"
            | "if"
            | "implements"
            | "import"
            | "instanceof"
            | "int"
            | "interface"
            | "long"
            | "native"
            | "new"
            | "null"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "return"
            | "short"
            | "static"
            | "strictfp"
            | "super"
            | "switch"
            | "synchronized"
            | "this"
            | "throw"
            | "throws"
            | "transient"
            | "true"
            | "try"
            | "void"
            | "volatile"
            | "while"
    )
}

fn is_java_identifier_start(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphabetic()
}

fn is_java_identifier_part(c: char) -> bool {
    is_java_identifier_start(c) || c.is_numeric()
}

fn validate_java_identifier(s: &str) -> Option<String> {
    if is_java_keyword(s) {
        return Some("cannot be a Java keyword".to_string());
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return Some("cannot be empty".to_string());
    };
    if !is_java_identifier_start(first) {
        return Some(format!("cannot start with the character '`{first}`'"));
    }
    for c in chars {
        if !is_java_identifier_part(c) {
            return Some(format!("cannot contain the character '`{c}`'"));
        }
    }
    None
}

/// Decodes `\uDDDD` (4 decimal digits, parsed radix 16) matching `OnClickDetector.visitAttribute`.
fn decode_unicode_escapes(val: &str) -> String {
    if !val.contains("\\u") {
        return val.to_string();
    }
    let bytes = val.as_bytes();
    let mut out = String::with_capacity(val.len());
    let mut i = 0;
    let mut last = 0;
    while i + 6 <= bytes.len() {
        if bytes[i] == b'\\'
            && bytes[i + 1] == b'u'
            && bytes[i + 2..i + 6].iter().all(|b| b.is_ascii_digit())
        {
            out.push_str(&val[last..i]);
            if let Ok(code) = u32::from_str_radix(&val[i + 2..i + 6], 16) {
                if let Some(ch) = char::from_u32(code) {
                    out.push(ch);
                }
            }
            i += 6;
            last = i;
        } else {
            i += 1;
        }
    }
    out.push_str(&val[last..]);
    out
}

/// Standard Levenshtein edit distance bounded by `max` (`Lint.editDistance`).
fn edit_distance(s: &str, t: &str, max: usize) -> usize {
    if s == t {
        return 0;
    }
    let s: Vec<char> = s.chars().collect();
    let t: Vec<char> = t.chars().collect();
    let n = s.len();
    let m = t.len();
    if n.abs_diff(m) > max {
        return usize::MAX;
    }
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr = vec![0usize; m + 1];
    for i in 1..=n {
        curr[0] = i;
        let mut row_min = curr[0];
        for j in 1..=m {
            let cost = usize::from(s[i - 1] != t[j - 1]);
            let v = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
            curr[j] = v;
            row_min = row_min.min(v);
        }
        if row_min > max {
            return usize::MAX;
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m]
}

fn has_jvm_static(cx: &mut Typed, fun_node: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let Some(ml) = tree.child(fun_node, K::ModifierList) else {
        return false;
    };
    for child in tree.children(ml) {
        let entries: Vec<u32> = match tree.k(child) {
            K::AnnotationEntry => vec![child],
            K::Annotation => tree.children(child).filter(|&c| tree.k(c) == K::AnnotationEntry).collect(),
            _ => continue,
        };
        for entry in entries {
            let Some(tr) = tree.descendants(entry).find(|&n| tree.k(n) == K::TypeReference) else {
                continue;
            };
            if let Ty::Class { fq, .. } = cx.sem.type_of_ref(tr) {
                if fq.as_ref() == "kotlin.jvm.JvmStatic" {
                    return true;
                }
            } else {
                let raw = f.text_str(tr).trim();
                if raw == "JvmStatic" || raw == "kotlin.jvm.JvmStatic" {
                    return true;
                }
            }
        }
    }
    false
}

fn fun_has_single_view_param(cx: &mut Typed, fun_node: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    if receiver_and_type(f, fun_node).0.is_some() {
        return false;
    }
    let mut params = psi::value_params(f, fun_node);
    let Some(p0) = params.next() else {
        return false;
    };
    if params.next().is_some() {
        return false;
    }
    let Some(tr) = tree.child(p0, K::TypeReference) else {
        return false;
    };
    matches!(cx.sem.type_of_ref(tr), Ty::Class { fq, .. } if fq.as_ref() == "android.view.View")
}

fn record_activity_fun(
    cx: &mut Typed,
    fun_node: u32,
    class_simple: &str,
    is_static: bool,
    out: &mut Sink,
) {
    let f = cx.f;
    // Kotlin `internal` methods are name-mangled on JVM (`name$module`), so lint does not match them.
    if f.has_modifier(fun_node, Soft::Internal) {
        return;
    }
    let Some(name_bytes) = f.name(fun_node) else {
        return;
    };
    if !fun_has_single_view_param(cx, fun_node) {
        return;
    }
    let non_public = f.has_modifier(fun_node, Soft::Private) || f.has_modifier(fun_node, Soft::Protected);
    let mut flags = 0u64;
    if non_public {
        flags |= FLAG_NON_PUBLIC;
    }
    if is_static {
        flags |= FLAG_STATIC;
    }
    // `OnClickDetector.visitClass`:
    // - non-public reports at `context.getNameLocation(method)`
    // - static reports at `context.getLocation(method)` (or `static` keyword in Java; in Kotlin `@JvmStatic fun ...` starts at `fun_node.span.0`)
    let off = if !non_public && is_static {
        f.span(fun_node).0
    } else {
        f.name_node(fun_node)
            .map(|n| f.span(n).0)
            .unwrap_or_else(|| f.span(fun_node).0)
    };
    out.fact(
        ONCLICK_METHOD,
        fun_node,
        off,
        name_bytes,
        class_simple.as_bytes(),
        b"",
        flags,
    );
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["onClick"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        let raw = f.value(a);
        let Ok(val) = std::str::from_utf8(&raw) else {
            return;
        };
        if val.is_empty() || java_trim(val.as_bytes()).is_empty() {
            out.report_attr(&ON_CLICK, e, a, "`onClick` attribute value cannot be empty");
            return;
        }
        if val.starts_with("@{") || val.starts_with("@={") {
            return;
        }
        if val.contains(' ') {
            out.report_value(
                &ON_CLICK,
                e,
                a,
                "There should be no spaces in the `onClick` handler name",
            );
            return;
        }
        if val.starts_with('@') {
            return;
        }
        let decoded = decode_unicode_escapes(val);
        if let Some(reason) = validate_java_identifier(&decoded) {
            out.report_value(
                &ON_CLICK,
                e,
                a,
                format!("`onClick` handler method name {reason}"),
            );
            return;
        }
        out.fact(ONCLICK_ATTR, e, a.name_start, decoded.as_bytes(), b"", b"", 0);
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if !out.is_enabled(&ON_CLICK) {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let classes: Vec<(u32, String)> = cx
            .sem
            .fs
            .decls
            .iter()
            .filter_map(|d| {
                if !matches!(d.kind, DeclKind::Class | DeclKind::Object) || d.node >= tree.len() {
                    return None;
                }
                Some((d.node, d.name.to_string()))
            })
            .collect();

        for (cls_node, cls_name) in classes {
            if !cx.class_node_is_subclass_of(cls_node, "android.app.Activity") {
                continue;
            }
            let Some(body) = tree.child(cls_node, K::ClassBody) else {
                continue;
            };
            let members: Vec<u32> = tree.children(body).collect();
            for m in members {
                match tree.k(m) {
                    K::Fun => record_activity_fun(cx, m, &cls_name, false, out),
                    K::ObjectDeclaration if f.has_modifier(m, Soft::Companion) => {
                        if let Some(cbody) = tree.child(m, K::ClassBody) {
                            let cfuns: Vec<u32> = tree
                                .children(cbody)
                                .filter(|&c| tree.k(c) == K::Fun)
                                .collect();
                            for cf in cfuns {
                                if has_jvm_static(cx, cf) {
                                    record_activity_fun(cx, cf, &cls_name, true, out);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&ON_CLICK) || p.classpath.is_empty() {
            return;
        }
        let mut names: BTreeMap<String, crate::rules::Fact> = BTreeMap::new();
        for fact in p.own_lint_order(ONCLICK_ATTR) {
            names.insert(p.str(fact.a).to_string(), *fact);
        }
        if names.is_empty() {
            return;
        }

        let mut similar: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for fact in p.own_lint_order(ONCLICK_METHOD) {
            if names.is_empty() {
                break;
            }
            let mname = p.str(fact.a);
            let cname = p.str(fact.b);
            if names.remove(mname).is_some() {
                if fact.n & FLAG_NON_PUBLIC != 0 {
                    out.report(
                        &ON_CLICK,
                        fact,
                        format!("`onClick` handler `{mname}(View)` must be public"),
                    );
                } else if fact.n & FLAG_STATIC != 0 {
                    out.report(
                        &ON_CLICK,
                        fact,
                        format!("`onClick` handler `{mname}(View)` should not be static"),
                    );
                }
            } else {
                for required in names.keys() {
                    if edit_distance(required, mname, 2) <= 2 {
                        similar
                            .entry(required.clone())
                            .or_default()
                            .push(format!("{cname}#{mname}"));
                        break;
                    }
                }
            }
        }

        for (name, attr_fact) in names {
            if out.suppressed_at(&ON_CLICK, &attr_fact) {
                continue;
            }
            let mut msg = format!(
                "Corresponding method handler '`public void {name}(android.view.View)`' not found"
            );
            if let Some(mut sims) = similar.remove(&name) {
                sims.sort();
                msg.push_str(&format!(" (did you mean `{}` ?)", sims.join(", ")));
            }
            out.report(&ON_CLICK, &attr_fact, msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_unicode_escapes, edit_distance, validate_java_identifier};

    #[test]
    fn on_click_helpers_match_lint() {
        assert_eq!(decode_unicode_escapes("unicode\\u0041Click"), "unicodeAClick");
        assert_eq!(decode_unicode_escapes("noEscape"), "noEscape");
        assert_eq!(validate_java_identifier("validClick"), None);
        assert_eq!(validate_java_identifier("class").as_deref(), Some("cannot be a Java keyword"));
        assert_eq!(validate_java_identifier("1bad").as_deref(), Some("cannot start with the character '`1`'"));
        assert_eq!(validate_java_identifier("bad-id").as_deref(), Some("cannot contain the character '`-`'"));
        assert_eq!(edit_distance("myClickHandlr", "myClickHandler", 2), 1);
        assert_eq!(edit_distance("saveItme", "saveItem", 2), 2);
        assert!(edit_distance("abc", "abcdef", 2) > 2);
    }
}
