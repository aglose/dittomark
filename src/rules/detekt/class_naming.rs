//! detekt `ClassNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/ClassNaming.kt
//! Default options: {"aliases": ["ClassName"], "classPattern": "[A-Z][a-zA-Z0-9]*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ClassNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["ClassName"],
};

/// A naming rule's pattern option: its text, which the message quotes, and a matcher for it.
///
/// Shared by the naming rules of this directory that take a pattern (`ClassNaming`,
/// `EnumNaming`, `FunctionNaming`, `FunctionParameterNaming`, `ConstructorParameterNaming`).
/// Every name of every file is matched, so the shape all of detekt's defaults have,
/// `[class][class]*` over ASCII letters, digits and `_`, is matched as two bit sets without
/// allocating; any other pattern goes to the prelude's `Regex`.
pub(super) struct NamePattern {
    text: String,
    matcher: Matcher,
}

enum Matcher {
    /// `[first][rest]*`: one bit per ASCII character.
    Sets { first: u128, rest: u128 },
    Regex(Regex),
    /// A pattern that does not compile: detekt fails the run, and so does greenlight (the option is
    /// reported invalid); the rule reports nothing.
    Unsupported,
}

impl Default for NamePattern {
    fn default() -> NamePattern {
        NamePattern { text: String::new(), matcher: Matcher::Unsupported }
    }
}

impl NamePattern {
    /// The option `key` (`String.toRegex()` of its text): a pattern that does not compile is an
    /// invalid option.
    pub(super) fn option(cfg: &RuleConfig, key: &str, default: &str) -> NamePattern {
        let text = cfg.str(key, default);
        let matcher = match two_sets(text.as_bytes()) {
            Some((first, rest)) => Matcher::Sets { first, rest },
            None => match Regex::new(&text) {
                Ok(re) => Matcher::Regex(re),
                Err(e) => {
                    cfg.invalid(key, e);
                    Matcher::Unsupported
                }
            },
        };
        NamePattern { text, matcher }
    }

    /// The pattern as configured: what Kotlin's `Regex.toString()` puts in the message.
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn supported(&self) -> bool {
        !matches!(self.matcher, Matcher::Unsupported)
    }

    /// `name.matches(pattern)`: the whole name.
    #[inline]
    pub(super) fn matches(&self, name: &[u8]) -> bool {
        match &self.matcher {
            Matcher::Sets { first, rest } => match name.split_first() {
                // A non-ASCII byte is part of a character no ASCII class contains.
                Some((&c, tail)) => c < 128 && (first >> c) & 1 == 1 && tail.iter().all(|&c| c < 128 && (rest >> c) & 1 == 1),
                None => false,
            },
            Matcher::Regex(re) => std::str::from_utf8(name).map_or(false, |s| re.matches(s)),
            Matcher::Unsupported => false,
        }
    }
}

/// The `excludeClassPattern` option. detekt's default, `$^`, can only match the empty string,
/// which no class is named, so it is `None` and costs nothing.
pub(super) fn exclude_pattern(cfg: &RuleConfig) -> Option<NamePattern> {
    if cfg.str("excludeClassPattern", "$^") == "$^" {
        None
    } else {
        Some(NamePattern::option(cfg, "excludeClassPattern", "$^"))
    }
}

/// Parses `[…][…]*` where each class lists ASCII letters, digits, `_` and ranges of them.
fn two_sets(p: &[u8]) -> Option<(u128, u128)> {
    let (first, p) = ascii_class(p)?;
    let (rest, p) = ascii_class(p)?;
    if p == b"*" {
        Some((first, rest))
    } else {
        None
    }
}

fn ascii_class(p: &[u8]) -> Option<(u128, &[u8])> {
    let plain = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    if p.first() != Some(&b'[') {
        return None;
    }
    let mut set = 0u128;
    let mut i = 1;
    loop {
        let c = *p.get(i)?;
        if c == b']' {
            break;
        }
        if !plain(c) {
            return None;
        }
        if p.get(i + 1) == Some(&b'-') {
            let d = *p.get(i + 2)?;
            if !plain(d) || d < c {
                return None;
            }
            for x in c..=d {
                set |= 1u128 << x;
            }
            i += 3;
        } else {
            set |= 1u128 << c;
            i += 1;
        }
    }
    if i == 1 {
        return None;
    }
    Some((set, &p[i + 1..]))
}

/// `KtClassOrObject.getName()`: the identifier without backticks; and for a companion object
/// without one, `Companion`, unless it is (wrongly) declared at top level.
pub(super) fn class_or_object_name<'a>(f: &KtFile<'a>, c: u32) -> Option<&'a [u8]> {
    match f.name(c) {
        Some(name) => Some(name),
        None if f.tree.k(c) == K::ObjectDeclaration && is_companion(f, c) && !is_top_level(f, c) => Some(b"Companion"),
        None => None,
    }
}

/// The kinds that are a `KtClassOrObject` (an enum entry is a `KtClass`).
pub(super) const CLASS_OR_OBJECT: &[K] = &[K::Class, K::ObjectDeclaration, K::EnumEntry];

pub struct Rule {
    class_pattern: NamePattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { class_pattern: NamePattern::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.class_pattern = NamePattern::option(cfg, "classPattern", "[A-Z][a-zA-Z0-9]*");
    }

    fn kinds(&self) -> &'static [K] {
        if self.class_pattern.supported() {
            &[K::Class, K::ObjectDeclaration]
        } else {
            &[]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // No name identifier: an object literal, or a companion object without a name.
        let Some(name) = f.name(n) else { return };
        if self.class_pattern.matches(name) {
            return;
        }
        // Quirk: the rule overrides `visitClassOrObject` without calling super, so the visitor
        // never descends into a class or object, and nothing declared inside one is checked:
        // not a nested class, not a class local to a member function, not an enum entry (which
        // is a `KtClass` too, and would be checked if it were reached).
        if f.tree.ancestor(n, CLASS_OR_OBJECT).is_some() {
            return;
        }
        out.name(f, n, format!("Class and Object names should match the pattern: {}", self.class_pattern.text()));
    }
}
