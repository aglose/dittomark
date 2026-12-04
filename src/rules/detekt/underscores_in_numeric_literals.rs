//! detekt `UnderscoresInNumericLiterals` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnderscoresInNumericLiterals.kt
//! Default options: {"acceptableLength": 4, "allowNonStandardGrouping": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnderscoresInNumericLiterals",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    acceptable_length: i64,
    allow_non_standard_grouping: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { acceptable_length: 4, allow_non_standard_grouping: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `normalizeForMatching`, minus the lowercasing: one `l`, then one `d`, then one `f`
/// taken off the end, in that order and each only if it is there now.
fn normalize(mut text: &[u8]) -> &[u8] {
    for suffix in [b'l', b'd', b'f'] {
        if let Some((&last, rest)) = text.split_last() {
            if last.to_ascii_lowercase() == suffix {
                text = rest;
            }
        }
    }
    text
}

/// Whether the text, underscores aside, is a number `String.toDoubleOrNull` reads: digits with
/// an optional fraction and exponent. Anything else is left alone by the rule, which is why an
/// unsigned literal (`1000000u`) is never reported.
fn is_decimal(text: &[u8]) -> bool {
    let mut it = text.iter().copied().filter(|&b| b != b'_').peekable();
    let mut digits = 0;
    while it.peek().map_or(false, |b| b.is_ascii_digit()) {
        it.next();
        digits += 1;
    }
    if it.peek() == Some(&b'.') {
        it.next();
        while it.peek().map_or(false, |b| b.is_ascii_digit()) {
            it.next();
            digits += 1;
        }
    }
    if digits == 0 {
        return false;
    }
    if matches!(it.peek(), Some(b'e') | Some(b'E')) {
        it.next();
        if matches!(it.peek(), Some(b'+') | Some(b'-')) {
            it.next();
        }
        let mut exponent = 0;
        while it.peek().map_or(false, |b| b.is_ascii_digit()) {
            it.next();
            exponent += 1;
        }
        if exponent == 0 {
            return false;
        }
    }
    it.next().is_none()
}

/// `\d{1,3}(?:_\d{3})*`, matching the whole text.
fn has_only_standard_grouping(number: &[u8]) -> bool {
    let mut groups = number.split(|&b| b == b'_');
    let first = groups.next().unwrap_or(b"");
    (1..=3).contains(&first.len()) && first.iter().all(u8::is_ascii_digit) && groups.all(|g| g.len() == 3 && g.iter().all(u8::is_ascii_digit))
}

/// detekt's `isSerialUidProperty`: the literal is the initializer of a property named
/// `serialVersionUID` (directly, or under a prefix operator such as `-`) that is a member of a
/// class or object listing `Serializable` among its supertypes, or of such a class's companion.
fn is_serial_uid_property(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let mut property = tree.parent_of(n);
    if property.map(|p| tree.k(p)) == Some(K::Prefix) {
        property = property.and_then(|p| tree.parent_of(p));
    }
    let Some(property) = property.filter(|&p| tree.k(p) == K::Property) else { return false };
    if f.name(property) != Some(b"serialVersionUID") {
        return false;
    }
    // `containingClassOrObject`, twice if the first is a companion.
    let containing = |decl: u32| {
        let body = tree.parent_of(decl).filter(|&b| tree.k(b) == K::ClassBody)?;
        tree.parent_of(body).filter(|&c| matches!(tree.k(c), K::Class | K::ObjectDeclaration | K::EnumEntry))
    };
    let mut class = containing(property);
    if let Some(c) = class {
        if tree.k(c) == K::ObjectDeclaration && is_companion(f, c) {
            class = containing(c);
        }
    }
    let Some(list) = class.and_then(|c| tree.child(c, K::SuperTypeList)) else { return false };
    tree.children(list).any(|entry| f.text(entry) == b"Serializable")
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.acceptable_length = cfg.int("acceptableLength", 4);
        self.allow_non_standard_grouping = cfg.bool("allowNonStandardGrouping", false);
    }

    fn kinds(&self) -> &'static [K] {
        // Of the constant expressions only these can read as a number.
        &[K::IntConst, K::FloatConst]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let text = f.text(n);
        // Nearly every literal: too short to have too many digits, and no underscore to misplace.
        if (text.len() as i64) <= self.acceptable_length && !text.contains(&b'_') {
            return;
        }
        let text = normalize(text);
        if text.len() >= 2 && text[0] == b'0' && matches!(text[1], b'x' | b'X' | b'b' | b'B') {
            return;
        }
        if !is_decimal(text) {
            return;
        }
        // What is left of the decimal point (an exponent, if there is no point, stays in).
        let number = text.split(|&b| b == b'.').next().unwrap_or(b"");
        let msg = if !self.allow_non_standard_grouping && number.contains(&b'_') && !has_only_standard_grouping(number) {
            "The number contains a non standard grouping."
        } else if self.acceptable_length < 0 || number.split(|b| !b.is_ascii_digit()).any(|run| run.len() as i64 > self.acceptable_length) {
            // `\d{acceptableLength + 1,}` is found somewhere.
            "This number should be separated by underscores in order to increase readability."
        } else {
            return;
        };
        if is_serial_uid_property(f, n) {
            return;
        }
        out.node(f, n, msg);
    }
}
