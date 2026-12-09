//! detekt `TopLevelPropertyNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/TopLevelPropertyNaming.kt
//! Default options: {"constantPattern": "[A-Z][_A-Z0-9]*", "propertyPattern": "[A-Za-z][_A-Za-z0-9]*", "privatePropertyPattern": "_?[A-Za-z][_A-Za-z0-9]*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "TopLevelPropertyNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_CONSTANT_PATTERN: &str = "[A-Z][_A-Z0-9]*";
const DEFAULT_PROPERTY_PATTERN: &str = "[A-Za-z][_A-Za-z0-9]*";
const DEFAULT_PRIVATE_PROPERTY_PATTERN: &str = "_?[A-Za-z][_A-Za-z0-9]*";

/// `[A-Z][_A-Z0-9]*`, over the name's bytes.
fn default_constant(name: &[u8]) -> bool {
    match name {
        [first, rest @ ..] => first.is_ascii_uppercase() && rest.iter().all(|&c| c == b'_' || c.is_ascii_uppercase() || c.is_ascii_digit()),
        [] => false,
    }
}

/// `[A-Za-z][_A-Za-z0-9]*`, over the name's bytes.
fn default_property(name: &[u8]) -> bool {
    match name {
        [first, rest @ ..] => first.is_ascii_alphabetic() && rest.iter().all(|&c| c == b'_' || c.is_ascii_alphanumeric()),
        [] => false,
    }
}

/// `_?[A-Za-z][_A-Za-z0-9]*`: the same, after one optional underscore.
fn default_private_property(name: &[u8]) -> bool {
    default_property(name) || (name.first() == Some(&b'_') && default_property(&name[1..]))
}

/// A pattern option. detekt's default is matched by hand over the name's bytes; any other
/// pattern goes through the regex matcher.
struct Pattern {
    text: String,
    fast: Option<fn(&[u8]) -> bool>,
    regex: Option<Regex>,
}

impl Pattern {
    fn none() -> Pattern {
        Pattern { text: String::new(), fast: None, regex: None }
    }

    /// The option `key`. detekt's default is matched by hand; any other pattern is compiled,
    /// and one that does not compile is an invalid option, on which detekt fails the run.
    fn new(cfg: &RuleConfig, key: &str, default: &str, fast: fn(&[u8]) -> bool) -> Pattern {
        let text = cfg.str(key, default);
        if text == default {
            return Pattern { text, fast: Some(fast), regex: None };
        }
        Pattern { regex: cfg.regex(key, default), text, fast: None }
    }

    /// `name.matches(pattern)`: the whole name. True when the pattern is invalid (the run fails).
    fn matches(&self, name: &[u8]) -> bool {
        if let Some(fast) = self.fast {
            return fast(name);
        }
        match &self.regex {
            Some(r) => std::str::from_utf8(name).map_or(false, |s| r.matches(s)),
            None => true,
        }
    }
}

pub struct Rule {
    constant_pattern: Pattern,
    property_pattern: Pattern,
    private_property_pattern: Pattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { constant_pattern: Pattern::none(), property_pattern: Pattern::none(), private_property_pattern: Pattern::none() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let pattern = |key: &str, default: &str, fast: fn(&[u8]) -> bool| Pattern::new(cfg, key, default, fast);
        self.constant_pattern = pattern("constantPattern", DEFAULT_CONSTANT_PATTERN, default_constant);
        self.property_pattern = pattern("propertyPattern", DEFAULT_PROPERTY_PATTERN, default_property);
        self.private_property_pattern = pattern("privatePropertyPattern", DEFAULT_PRIVATE_PROPERTY_PATTERN, default_private_property);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `property.isTopLevel`: its parent is the file. A script's statements sit in its block,
        // so nothing in a script is top-level.
        if !is_top_level(f, n) {
            return;
        }

        let (pattern, what) = if f.has_modifier(n, Soft::Const) {
            (&self.constant_pattern, "Top level constant")
        } else if f.has_modifier(n, Soft::Private) {
            (&self.private_property_pattern, "Private top level property")
        } else {
            (&self.property_pattern, "Top level property")
        };
        // `property.name?.matches(pattern) != true`: a property without a name is reported too.
        if f.name(n).map_or(false, |name| pattern.matches(name)) {
            return;
        }
        // `isExtensionDeclaration()`: extension properties are named freely.
        // `receiverTypeReference` is the property's first type reference, if it stands before the
        // colon: in `val : Int = 1`, which has no name, `Int` is not a receiver (and the property
        // is reported), while `val String. = 1` has one.
        if let Some(ty) = f.tree.child(n, K::TypeReference) {
            let before_colon = f.own_token(n, T::Colon).map_or(true, |colon| f.span(ty).0 < f.tok(colon).start);
            if before_colon && f.name_node(n).map_or(true, |name| ty < name) {
                return;
            }
        }

        let msg = format!("{what} names should match the pattern: {}", pattern.text);
        match f.name_node(n) {
            Some(_) => out.name(f, n, msg),
            None => out.at(n, psi_start(f, n), msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kotlin::KtWorkspace;

    /// The (line, column) of everything the rule reports in a file of this name.
    fn run(path: &str, src: &str) -> Vec<(u32, u32)> {
        let mut ws = KtWorkspace::default();
        if path.ends_with(".kts") { ws.parse_script(src.as_bytes()) } else { ws.parse(src.as_bytes()) }
        let f = KtFile::new(path, src.as_bytes(), &ws.lexed, &ws.tree);
        let rule = Rule::default();
        let mut out = Sink::new();
        rule.file(&f, &mut out);
        for n in 0..ws.tree.len() {
            if rule.kinds().contains(&ws.tree.k(n)) {
                rule.node(&f, n, &mut out);
            }
        }
        out.raw.iter().map(|r| ws.lexed.line_col(src.as_bytes(), r.off)).collect()
    }

    // The engine does not run detekt rules on scripts yet, so `greenlight parity` cannot show this:
    // detekt reports nothing on the script fixture (its expected.xml).
    #[test]
    fn script_properties_are_not_top_level() {
        let src = include_str!("../../../tests/fixtures/detekt/TopLevelPropertyNaming-script/Script.kts");
        assert_eq!(run("Script.kts", src), []);
        assert_eq!(run("Script.kt", src), [(1, 5), (2, 11), (3, 13)]);
    }
}
