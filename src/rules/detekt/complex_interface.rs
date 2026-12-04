//! detekt `ComplexInterface` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/ComplexInterface.kt
//! Default options: {"allowedDefinitions": 10, "includeStaticDeclarations": false, "includePrivateDeclarations": false, "ignoreOverloaded": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComplexInterface",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_definitions: i64,
    include_static_declarations: bool,
    include_private_declarations: bool,
    ignore_overloaded: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_definitions: 10, include_static_declarations: false, include_private_declarations: false, ignore_overloaded: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// detekt's `calculateMembers`: the properties and functions directly in a class body.
    fn calculate_members(&self, f: &KtFile, body: u32) -> i64 {
        let tree = f.tree;
        let mut properties: i64 = 0;
        let mut functions: i64 = 0;
        // With `ignoreOverloaded`, functions count once per key: the name, or for an extension
        // `"<receiver text>.<name>"`. The keys are compared as the strings detekt builds, so a
        // function named `` `String.f` `` is the same as `fun String.f()`, as it is there; a
        // function without a name has the key `null`, which is not the string "null".
        let mut keys: Vec<Option<Vec<u8>>> = Vec::new();
        for m in tree.children(body) {
            let k = tree.k(m);
            if k != K::Property && k != K::Fun {
                continue;
            }
            if !self.include_private_declarations && f.has_modifier(m, Soft::Private) {
                continue;
            }
            if k == K::Property {
                properties += 1;
            } else if self.ignore_overloaded {
                let name = f.name(m);
                let key = match receiver_type(f, m) {
                    Some(receiver) => {
                        let mut key = f.text(receiver).to_vec();
                        key.push(b'.');
                        key.extend_from_slice(name.unwrap_or(b"null"));
                        Some(key)
                    }
                    None => name.map(|n| n.to_vec()),
                };
                if !keys.contains(&key) {
                    keys.push(key);
                    functions += 1;
                }
            } else {
                functions += 1;
            }
        }
        properties + functions
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_definitions = cfg.int("allowedDefinitions", 10);
        self.include_static_declarations = cfg.bool("includeStaticDeclarations", false);
        self.include_private_declarations = cfg.bool("includePrivateDeclarations", false);
        self.ignore_overloaded = cfg.bool("ignoreOverloaded", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !is_interface(f, n) {
            return;
        }
        let Some(body) = tree.child(n, K::ClassBody) else { return };
        let mut size = self.calculate_members(f, body);
        if self.include_static_declarations {
            // `companionObject()` is `companionObjects.singleOrNull { it.isCompanion() }`: with
            // two companions (which does not compile, but parses) there is none.
            let mut companions = tree.children(body).filter(|&m| tree.k(m) == K::ObjectDeclaration && is_companion(f, m));
            if let (Some(companion), None) = (companions.next(), companions.next()) {
                if let Some(companion_body) = tree.child(companion, K::ClassBody) {
                    size += self.calculate_members(f, companion_body);
                }
            }
        }
        if size > self.allowed_definitions {
            let name = f.name(n).map_or("null".into(), String::from_utf8_lossy);
            out.name(f, n, format!("The interface {name} is too complex. Consider splitting it up."));
        }
    }
}
