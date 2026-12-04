//! detekt `ObjectPropertyNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/ObjectPropertyNaming.kt
//! Default options: {"aliases": ["ObjectPropertyName"], "constantPattern": "[A-Za-z][_A-Za-z0-9]*", "propertyPattern": "[A-Za-z][_A-Za-z0-9]*", "privatePropertyPattern": "(_)?[A-Za-z][_A-Za-z0-9]*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ObjectPropertyNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["ObjectPropertyName"],
};

const DEFAULT_CONSTANT_PATTERN: &str = "[A-Za-z][_A-Za-z0-9]*";
const DEFAULT_PROPERTY_PATTERN: &str = "[A-Za-z][_A-Za-z0-9]*";
const DEFAULT_PRIVATE_PROPERTY_PATTERN: &str = "(_)?[A-Za-z][_A-Za-z0-9]*";

/// `[A-Za-z][_A-Za-z0-9]*`, over the name's bytes.
fn default_property(name: &[u8]) -> bool {
    match name {
        [first, rest @ ..] => first.is_ascii_alphabetic() && rest.iter().all(|&c| c == b'_' || c.is_ascii_alphanumeric()),
        [] => false,
    }
}

/// `(_)?[A-Za-z][_A-Za-z0-9]*`: the same, after one optional underscore.
fn default_private_property(name: &[u8]) -> bool {
    default_property(name) || (name.first() == Some(&b'_') && default_property(&name[1..]))
}

/// A pattern option. detekt's default is matched by hand over the name's bytes, which allocates
/// nothing; any other pattern goes through the regex matcher.
struct Pattern {
    text: String,
    fast: Option<fn(&[u8]) -> bool>,
    regex: Option<Regex>,
}

impl Pattern {
    fn none() -> Pattern {
        Pattern { text: String::new(), fast: None, regex: None }
    }

    fn new(rule: &str, key: &str, text: String, default: &str, fast: fn(&[u8]) -> bool) -> Pattern {
        if text == default {
            return Pattern { text, fast: Some(fast), regex: None };
        }
        let regex = match Regex::new(&text) {
            Ok(r) => Some(r),
            Err(e) => {
                // detekt would either use the pattern or fail on it; lintel can do neither, so
                // it says so and reports nothing where this pattern would decide.
                eprintln!("lintel: {rule}: {key}: {e}; nothing is reported where this pattern would decide");
                None
            }
        };
        Pattern { text, fast: None, regex }
    }

    /// `name.matches(pattern)`: the whole name. True when the pattern could not be compiled.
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
        let pattern = |key: &str, default: &str, fast: fn(&[u8]) -> bool| Pattern::new(META.id, key, cfg.str(key, default), default, fast);
        self.constant_pattern = pattern("constantPattern", DEFAULT_CONSTANT_PATTERN, default_property);
        self.property_pattern = pattern("propertyPattern", DEFAULT_PROPERTY_PATTERN, default_property);
        self.private_property_pattern = pattern("privatePropertyPattern", DEFAULT_PRIVATE_PROPERTY_PATTERN, default_private_property);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `isMember && getNonStrictParentOfType<KtClassOrObject>() is KtObjectDeclaration`: a
        // property directly in the body of an object, a companion object or an object literal
        // (and not of an enum entry or a class nested in one).
        let Some(body) = tree.parent_of(n) else { return };
        if tree.k(body) != K::ClassBody {
            return;
        }
        let Some(owner) = tree.parent_of(body) else { return };
        if tree.k(owner) != K::ObjectDeclaration {
            return;
        }

        let (pattern, what) = if f.has_modifier(n, Soft::Const) {
            (&self.constant_pattern, "Object constant")
        } else if f.has_modifier(n, Soft::Private) {
            (&self.private_property_pattern, "Private object property")
        } else {
            (&self.property_pattern, "Object property")
        };
        // `property.name?.matches(pattern) != true`: a property without a name is reported too.
        if f.name(n).map_or(false, |name| pattern.matches(name)) {
            return;
        }

        // detekt's `visitProperty` does not call `super`, so the visitor never descends into a
        // property: an object inside a property (its initializer, delegate or accessors) is never
        // looked at.
        if tree.ancestor(owner, &[K::Property]).is_some() {
            return;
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
    fn run(rule: &Rule, path: &str, src: &str) -> Vec<(u32, u32)> {
        let mut ws = KtWorkspace::default();
        if path.ends_with(".kts") { ws.parse_script(src.as_bytes()) } else { ws.parse(src.as_bytes()) }
        let f = KtFile::new(path, src.as_bytes(), &ws.lexed, &ws.tree);
        let mut out = Sink::new();
        rule.file(&f, &mut out);
        for n in 0..ws.tree.len() {
            if rule.kinds().contains(&ws.tree.k(n)) {
                rule.node(&f, n, &mut out);
            }
        }
        out.raw.iter().map(|r| ws.lexed.line_col(src.as_bytes(), r.off)).collect()
    }

    // The engine does not run detekt rules on scripts yet, so `lintel parity` cannot show this:
    // what detekt reports on the script fixture (its expected.xml).
    #[test]
    fn in_a_script() {
        let src = include_str!("../../../tests/fixtures/detekt/ObjectPropertyNaming-script/Script.kts");
        assert_eq!(run(&Rule::default(), "Script.kts", src), [(4, 9), (5, 15), (9, 9)]);
    }
}
