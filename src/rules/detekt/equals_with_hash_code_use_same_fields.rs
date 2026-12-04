//! detekt `EqualsWithHashCodeUseSameFields` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/EqualsWithHashCodeUseSameFields.kt
//! Default options: {"allowHashCodeSubset": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EqualsWithHashCodeUseSameFields",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

use super::equals_with_hash_code_exist::{is_equals_function, is_hash_code_function};

pub struct Rule {
    allow_hash_code_subset: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allow_hash_code_subset: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

const IN_EQUALS: u8 = 1;
const IN_HASH_CODE: u8 = 2;

fn unquote(name: &[u8]) -> &[u8] {
    if name.len() >= 2 && name[0] == b'`' {
        &name[1..name.len() - 1]
    } else {
        name
    }
}

fn add_name<'a>(names: &mut Vec<&'a [u8]>, name: Option<&'a [u8]>) {
    if let Some(name) = name {
        if !names.contains(&name) {
            names.push(name);
        }
    }
}

/// detekt's `extractReferencedFields`: mark the class properties whose name some
/// `KtNameReferenceExpression` in the function's body has. Any name reference counts, whatever
/// it refers to: a type's name, a call's, a named argument's label, `other.name`.
fn mark_referenced(f: &KtFile, fun: u32, props: &[&[u8]], used: &mut [u8], bit: u8) {
    let Some(body) = body_expression(f, fun) else { return };
    for d in body..f.tree.end[body as usize] {
        let name: &[u8] = match f.tree.k(d) {
            K::NameRef | K::ValueArgumentName => unquote(f.text(d)),
            // `$name` in a string holds a name reference in PSI (or a `this`).
            K::ShortTemplateEntry => unquote(&f.text(d)[1..]),
            // In PSI `this` and `super` hold a name reference whose name is the keyword, so a
            // property declared as `this` in backticks is "used" by every `this`.
            K::This => b"this",
            K::Super => b"super",
            _ => continue,
        };
        if let Some(i) = props.iter().position(|p| *p == name) {
            used[i] |= bit;
        }
    }
}

/// The names with exactly this use, sorted as Kotlin sorts strings (by UTF-16 code unit) and
/// joined with ", ".
fn missing(props: &[&[u8]], used: &[u8], only: u8) -> String {
    let mut names: Vec<String> = props.iter().zip(used).filter(|(_, &u)| u == only).map(|(p, _)| String::from_utf8_lossy(p).into_owned()).collect();
    names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    names.join(", ")
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_hash_code_subset = cfg.bool("allowHashCodeSubset", false);
    }

    fn kinds(&self) -> &'static [K] {
        // `KtClass`: a class or interface, or an enum entry. Not an object.
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(body) = tree.child(n, K::ClassBody) else { return };
        // The first member function of each kind.
        let (mut equals, mut hash_code) = (None, None);
        for m in tree.children(body) {
            if tree.k(m) == K::Fun {
                if equals.is_none() && is_equals_function(f, m) {
                    equals = Some(m);
                }
                if hash_code.is_none() && is_hash_code_function(f, m) {
                    hash_code = Some(m);
                }
            }
        }
        let (Some(equals), Some(hash_code)) = (equals, hash_code) else { return };
        // A data class is skipped, and detekt's visitor does not descend into it either: the
        // classes nested in a data class are never looked at.
        let mut cur = Some(n);
        while let Some(a) = cur {
            if tree.k(a) == K::Class && f.has_modifier(a, Soft::Data) {
                return;
            }
            cur = tree.parent_of(a);
        }

        // The class's properties: `val`/`var` parameters of the primary constructor, then the
        // properties in the body.
        let mut props: Vec<&[u8]> = Vec::new();
        if let Some(ctor) = tree.child(n, K::PrimaryConstructor) {
            for p in value_params(f, ctor) {
                if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                    add_name(&mut props, f.name(p));
                }
            }
        }
        for m in tree.children(body) {
            if tree.k(m) == K::Property {
                add_name(&mut props, f.name(m));
            }
        }
        if props.is_empty() {
            return;
        }
        let mut used = vec![0u8; props.len()];
        mark_referenced(f, equals, &props, &mut used, IN_EQUALS);
        mark_referenced(f, hash_code, &props, &mut used, IN_HASH_CODE);
        let missing_in_hash_code = used.contains(&IN_EQUALS);
        let missing_in_equals = used.contains(&IN_HASH_CODE);
        let report_hash_code = !self.allow_hash_code_subset && missing_in_hash_code;
        let msg = if missing_in_equals && report_hash_code {
            format!(
                "Properties used in equals() and hashCode() do not match. Missing in hashCode(): {}; missing in equals(): {}.",
                missing(&props, &used, IN_EQUALS),
                missing(&props, &used, IN_HASH_CODE)
            )
        } else if missing_in_equals {
            format!("Properties used in hashCode() are missing in equals(): {}.", missing(&props, &used, IN_HASH_CODE))
        } else if report_hash_code {
            format!("Properties used in equals() are missing in hashCode(): {}.", missing(&props, &used, IN_EQUALS))
        } else {
            return;
        };
        out.name(f, n, msg);
    }
}
