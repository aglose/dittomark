//! detekt `VariableMaxLength` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/VariableMaxLength.kt
//! Default options: {"maximumVariableNameLength": 64}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "VariableMaxLength",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    maximum_variable_name_length: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { maximum_variable_name_length: 64 };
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
        self.maximum_variable_name_length = cfg.int("maximumVariableNameLength", 64);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = f.name(n) else { return };
        // A name has at most as many UTF-16 units as bytes: most names stop here.
        if (name.len() as i64) <= self.maximum_variable_name_length || utf16_len(name) <= self.maximum_variable_name_length {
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
        out.name(f, n, format!("Variable names should be at most {} characters long.", self.maximum_variable_name_length));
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
        let src = include_str!("../../../tests/fixtures/detekt/VariableMaxLength-script/Script.kts");
        assert_eq!(run(&Rule::default(), "Script.kts", src), [(1, 5), (5, 9)]);
    }
}
