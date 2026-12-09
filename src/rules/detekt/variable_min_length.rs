//! detekt `VariableMinLength` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/VariableMinLength.kt
//! Default options: {"minimumVariableNameLength": 1}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "VariableMinLength",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    minimum_variable_name_length: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { minimum_variable_name_length: 1 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Kotlin's `String.length`: UTF-16 code units.
fn utf16_len(name: &[u8]) -> i64 {
    if name.is_ascii() {
        return name.len() as i64;
    }
    match std::str::from_utf8(name) {
        Ok(s) => s.encode_utf16().count() as i64,
        Err(_) => name.len() as i64,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.minimum_variable_name_length = cfg.int("minimumVariableNameLength", 1);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name_node) = f.name_node(n) else { return };
        let raw = f.text(name_node);
        let name = if raw.len() >= 2 && raw[0] == b'`' { &raw[1..raw.len() - 1] } else { raw };
        if utf16_len(name) >= self.minimum_variable_name_length {
            return;
        }
        // `isSingleUnderscore()` asks the identifier as written: a bare `_`, not one in backticks.
        if raw == b"_" {
            return;
        }
        if is_override(f, n) {
            return;
        }
        // detekt's `visitProperty` does not call `super`, so the visitor never descends into a
        // property: a variable declared inside another property's initializer, delegate or
        // accessors is never looked at.
        if f.tree.ancestor(n, &[K::Property]).is_some() {
            return;
        }
        out.name(f, n, format!("Variable names should be at least {} characters long.", self.minimum_variable_name_length));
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

    // The engine does not run detekt rules on scripts yet, so `greenlight parity` cannot show this:
    // what detekt reports on the script fixture (its expected.xml).
    #[test]
    fn in_a_script() {
        // The fixture's config.yml: minimumVariableNameLength: 2.
        let src = include_str!("../../../tests/fixtures/detekt/VariableMinLength-script/Script.kts");
        assert_eq!(run(&Rule { minimum_variable_name_length: 2 }, "Script.kts", src), [(1, 5), (5, 9)]);
    }
}
