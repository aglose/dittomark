//! detekt `LabeledExpression` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/LabeledExpression.kt
//! Default options: {"ignoredLabels": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LabeledExpression",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignored_labels: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignored_labels: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `Character.toUpperCase(codePoint)`: the simple (one-character) mapping. Rust gives the full
/// mapping, which is longer for a few characters; of those, only the Greek letters with a
/// ypogegrammeni have a simple mapping (to their title-case form), the rest map to themselves.
fn java_upper(c: char) -> char {
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) => u,
        _ => match c as u32 {
            0x1F80..=0x1F87 | 0x1F90..=0x1F97 | 0x1FA0..=0x1FA7 => char::from_u32(c as u32 + 8).unwrap_or(c),
            0x1FB3 | 0x1FC3 | 0x1FF3 => char::from_u32(c as u32 + 9).unwrap_or(c),
            _ => c,
        },
    }
}

/// `Character.toLowerCase(codePoint)`: the simple mapping. Only `İ` has a longer full one.
fn java_lower(c: char) -> char {
    if c == '\u{130}' {
        return 'i';
    }
    let mut low = c.to_lowercase();
    match (low.next(), low.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// How `java.lang.String.regionMatches(ignoreCase = true, …)` (which Kotlin's
/// `contains(other, ignoreCase = true)` uses on the JVM) compares two code points: equal as
/// they are, or in upper case, or as the lower case of their upper case, each by the simple
/// one-character mappings (`İ` matches `i`; `ß` does not match `ss`).
fn char_eq_ignore_case(a: char, b: char) -> bool {
    if a == b {
        return true;
    }
    let (ua, ub) = (java_upper(a), java_upper(b));
    ua == ub || java_lower(ua) == java_lower(ub)
}

/// Kotlin's `String.contains(other, ignoreCase = true)`.
fn contains_ignore_case(text: &str, part: &str) -> bool {
    if part.is_empty() {
        return true;
    }
    let mut rest = text;
    loop {
        let mut a = rest.chars();
        let mut b = part.chars();
        loop {
            match (b.next(), a.next()) {
                (None, _) => return true,
                (Some(_), None) => return false,
                (Some(y), Some(x)) if char_eq_ignore_case(x, y) => {}
                _ => break,
            }
        }
        let mut next = rest.chars();
        next.next();
        rest = next.as_str();
    }
}

/// `KtClass`: a class, an interface, or an enum entry (`KtEnumEntry` extends `KtClass`). An
/// object is not one.
const KT_CLASS: &[K] = &[K::Class, K::EnumEntry];

impl Rule {
    /// detekt's `isNotReferencingOuterClass` for `this@label`.
    fn is_not_referencing_outer_class(&self, f: &KtFile, this: u32, label: &[u8]) -> bool {
        let tree = f.tree;
        // `containingClass()` is the nearest enclosing `KtClass`, objects skipped. Without one
        // (`this@apply` in a top-level function, `this@Obj` in an object) nothing is reported.
        let Some(class) = tree.ancestor(this, KT_CLASS) else { return false };
        // The class itself may be named if it is not `inner`, or if the nearest enclosing
        // function, wherever that is, is an extension (there `this` alone is the receiver).
        let allowed = !f.has_modifier(class, Soft::Inner) || tree.ancestor(this, &[K::Fun]).map_or(false, |fun| receiver_type(f, fun).is_some());
        if allowed && f.name(class) == Some(label) {
            return false;
        }
        // The classes around it may always be named.
        let mut outer = tree.ancestor(class, KT_CLASS);
        while let Some(c) = outer {
            if f.name(c) == Some(label) {
                return false;
            }
            outer = tree.ancestor(c, KT_CLASS);
        }
        true
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // Not a glob: one `*` is taken off each end and what is left is looked for anywhere in
        // the label, ignoring case.
        self.ignored_labels = cfg
            .list("ignoredLabels", &[])
            .iter()
            .map(|l| {
                let l = l.strip_prefix('*').unwrap_or(l);
                l.strip_suffix('*').unwrap_or(l).to_string()
            })
            .collect();
    }

    fn kinds(&self) -> &'static [K] {
        // A `KtExpressionWithLabel` that has a label: `return@x`, `break@x`, `continue@x`,
        // `this@x`, `super@x`, and the labeled expression `x@ …` itself. The finding is at the
        // label (PSI's `LABEL`, which starts where its `LABEL_QUALIFIER` does), `@` included.
        &[K::LabelQualifier]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(parent) = tree.parent_of(n) else { return };
        // `getReferencedName()`: the identifier, without the `@` and without backticks.
        let text = f.text(n);
        let text = text.strip_prefix(b"@").or_else(|| text.strip_suffix(b"@")).unwrap_or(text);
        let name = if text.len() >= 2 && text[0] == b'`' { &text[1..text.len() - 1] } else { text };
        if tree.k(parent) == K::This && !self.is_not_referencing_outer_class(f, parent, name) {
            return;
        }
        if !self.ignored_labels.is_empty() {
            let name = String::from_utf8_lossy(name);
            if self.ignored_labels.iter().any(|l| contains_ignore_case(&name, l)) {
                return;
            }
        }
        out.node(f, n, "Expression with labels increase complexity and affect maintainability.");
    }
}
