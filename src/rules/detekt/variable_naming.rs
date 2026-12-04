//! detekt `VariableNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/VariableNaming.kt
//! Default options: {"aliases": ["PropertyName"], "variablePattern": "[a-z][A-Za-z0-9]*", "privateVariablePattern": "(_)?[a-z][A-Za-z0-9]*", "excludeClassPattern": "$^"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "VariableNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["PropertyName"],
};

const DEFAULT_VARIABLE_PATTERN: &str = "[a-z][A-Za-z0-9]*";
const DEFAULT_PRIVATE_VARIABLE_PATTERN: &str = "(_)?[a-z][A-Za-z0-9]*";
const DEFAULT_EXCLUDE_CLASS_PATTERN: &str = "$^";

/// `[a-z][A-Za-z0-9]*`, over the name's bytes.
fn default_variable(name: &[u8]) -> bool {
    match name {
        [first, rest @ ..] => first.is_ascii_lowercase() && rest.iter().all(|c| c.is_ascii_alphanumeric()),
        [] => false,
    }
}

/// `(_)?[a-z][A-Za-z0-9]*`: the same, after one optional underscore.
fn default_private_variable(name: &[u8]) -> bool {
    default_variable(name) || (name.first() == Some(&b'_') && default_variable(&name[1..]))
}

/// `$^`: the end, then the start. Only the empty name is both, so no class is excluded.
fn default_exclude_class(name: &[u8]) -> bool {
    name.is_empty()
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
    variable_pattern: Pattern,
    private_variable_pattern: Pattern,
    exclude_class_pattern: Pattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { variable_pattern: Pattern::none(), private_variable_pattern: Pattern::none(), exclude_class_pattern: Pattern::none() };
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
        self.variable_pattern = pattern("variablePattern", DEFAULT_VARIABLE_PATTERN, default_variable);
        self.private_variable_pattern = pattern("privateVariablePattern", DEFAULT_PRIVATE_VARIABLE_PATTERN, default_private_variable);
        self.exclude_class_pattern = pattern("excludeClassPattern", DEFAULT_EXCLUDE_CLASS_PATTERN, default_exclude_class);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(parent) = tree.parent_of(n) else { return };
        // `isTopLevel`: its parent is the file. In a script (`.kts`) the compiler puts the
        // statements in a block inside a `KtScript`, so a script's own properties are not
        // top-level and are checked; lintel's tree has them directly in the file.
        if tree.k(parent) == K::File && !f.path.ends_with(".kts") {
            return;
        }
        // `nameAsSafeName.isSpecial`: no name.
        let Some(name_node) = f.name_node(n) else { return };
        // `isSingleUnderscore()` asks the identifier as written: a bare `_`, not one in backticks.
        let raw = f.text(name_node);
        if raw == b"_" {
            return;
        }
        let name = if raw.len() >= 2 && raw[0] == b'`' { &raw[1..raw.len() - 1] } else { raw };

        let private = f.has_modifier(n, Soft::Private);
        let pattern = if private { &self.private_variable_pattern } else { &self.variable_pattern };
        if pattern.matches(name) {
            return;
        }
        if is_override(f, n) {
            return;
        }
        // `containingClassOrObject?.name?.matches(excludeClassPattern)`: the class (or enum
        // entry) the property is a member of; a local variable has none.
        if tree.k(parent) == K::ClassBody {
            let excluded = tree.parent_of(parent).and_then(|owner| f.name(owner)).map_or(false, |class| self.exclude_class_pattern.matches(class));
            if excluded {
                return;
            }
        }
        // `getNonStrictParentOfType<KtObjectDeclaration>() != null`: anything inside an object, a
        // companion object or an object literal, at any depth, is left to ObjectPropertyNaming
        // (which looks only at the object's own properties, so the locals of an object's functions
        // are checked by neither).
        // And detekt's `visitProperty` does not call `super`, so the visitor never descends into a
        // property: a variable declared inside another property's initializer, delegate or
        // accessors is never looked at.
        let mut cur = Some(parent);
        while let Some(a) = cur {
            if matches!(tree.k(a), K::ObjectDeclaration | K::Property) {
                return;
            }
            cur = tree.parent_of(a);
        }

        let what = if private { "Private variable" } else { "Variable" };
        out.name(f, n, format!("{what} names should match the pattern: {}", pattern.text));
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

    // The engine does not run detekt rules on scripts yet, so `lintel parity` cannot show this:
    // what detekt reports on the script fixture (its expected.xml), and on the same text as `.kt`.
    #[test]
    fn script_properties_are_not_top_level() {
        let src = include_str!("../../../tests/fixtures/detekt/VariableNaming-script/Script.kts");
        assert_eq!(run("Script.kts", src), [(1, 5), (3, 13), (5, 11), (6, 5), (12, 9), (16, 9), (24, 9), (28, 9)]);
        assert_eq!(run("Script.kt", src), [(12, 9), (16, 9), (24, 9), (28, 9)]);
    }
}
