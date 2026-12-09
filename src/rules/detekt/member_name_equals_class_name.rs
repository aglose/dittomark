//! detekt `MemberNameEqualsClassName` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/MemberNameEqualsClassName.kt
//! Default options: {"ignoreOverridden": true}
//!
//! A rule of the second pass. detekt visits every class (an enum entry with a body too, an
//! interface not) and every object declaration that is not a companion object, and reports the
//! functions and properties of its body (not the primary constructor's parameters) whose name equals
//! the class's or object's name, ignoring case; with `ignoreOverridden` the ones with `override`
//! are left out. The members of the class's companion object are looked at too, against the
//! class's name, and a function of the companion that is a factory (it makes an instance of the
//! class) is left out. The finding is the member.
//!
//! A function is a factory when
//!
//! - it has a declared return type: when that type is a plain name, possibly with arguments and a
//!   qualifier, whose last segment is the class's name (`Foo`, `a.Foo<T>`, not `Foo?`);
//! - it has a block body and no declared type: never;
//! - otherwise (an expression body, or none) the class of the return type, declared or inferred,
//!   is the class itself (a nullable type's class is its class). This is the one question for the
//!   resolver, and an expression whose type it cannot tell leaves the function alone.

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MemberNameEqualsClassName",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_overridden: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { ignore_overridden: true }
    }
}

const CLASS_MESSAGE: &str = "A member is named after the class. This might result in confusion. Either rename the member or change it to a constructor.";
const OBJECT_MESSAGE: &str = "A member is named after the object. This might result in confusion. Please rename the member.";

/// A name as `KtNamedDeclaration.name` gives it: without backticks.
fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

/// `Char.equals(other, ignoreCase = true)`: the same, or the same in upper case, or in lower case.
fn char_eq_ignore_case(a: char, b: char) -> bool {
    fn single<I: Iterator<Item = char>>(mut it: I) -> Option<char> {
        let c = it.next()?;
        if it.next().is_some() {
            None
        } else {
            Some(c)
        }
    }
    if a == b {
        return true;
    }
    let (ua, ub) = (single(a.to_uppercase()).unwrap_or(a), single(b.to_uppercase()).unwrap_or(b));
    if ua == ub {
        return true;
    }
    single(ua.to_lowercase()).unwrap_or(ua) == single(ub.to_lowercase()).unwrap_or(ub)
}

fn eq_ignore_case(a: &[u8], b: &[u8]) -> bool {
    let (Ok(a), Ok(b)) = (std::str::from_utf8(a), std::str::from_utf8(b)) else { return a == b };
    let (mut x, mut y) = (a.chars(), b.chars());
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (Some(p), Some(q)) if char_eq_ignore_case(p, q) => {}
            _ => return false,
        }
    }
}

/// The functions and properties directly in the body of a class or object, with the
/// `ignoreOverridden` filter applied, whose name is `name`.
fn misnamed<'a>(f: &'a KtFile, owner: u32, name: &'a [u8], ignore_overridden: bool) -> impl Iterator<Item = u32> + 'a {
    let body = f.tree.child(owner, K::ClassBody);
    body.into_iter().flat_map(move |b| f.tree.children(b)).filter(move |&m| {
        matches!(f.tree.k(m), K::Fun | K::Property) && !(ignore_overridden && is_override(f, m)) && f.name(m).is_some_and(|n| eq_ignore_case(unquote(n), name))
    })
}

/// Whether a companion object's function is a factory of the class: `Some(true)`, `Some(false)`,
/// or `None` where it cannot be told.
fn is_factory(cx: &mut Sem, fun: u32, class: u32, class_name: &[u8]) -> Option<bool> {
    let f = cx.f;
    if let Some(tr) = return_type(f, fun) {
        // `(typeReference.typeElement as? KtUserType)?.referencedName ?: typeReference.text`
        let element = f.tree.children(tr).find(|&c| f.tree.k(c) != K::ModifierList);
        return Some(match element {
            Some(u) if f.tree.k(u) == K::UserType => f.tree.children(u).filter(|&c| f.tree.k(c) == K::NameRef).last().is_some_and(|n| unquote(f.text(n)) == class_name),
            _ => false,
        });
    }
    if body_block(f, fun).is_some() {
        return Some(false);
    }
    let class_fq = cx.class_fq_of_node(class)?;
    let Some(body) = body_expression(f, fun) else { return Some(false) };
    // `null` is a `Nothing?`, `X::class` a `KClass<X>`: neither is the class.
    if matches!(f.tree.k(deparenthesize(f, body)), K::Null | K::ClassLiteral) {
        return Some(false);
    }
    match cx.type_of(body) {
        Ty::Class { fq, .. } => Some(*fq == *class_fq),
        Ty::Param { .. } => Some(false),
        Ty::Unknown => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_overridden = cfg.bool("ignoreOverridden", true);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::EnumEntry, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = f.name(n).map(unquote) else { return };
        if f.tree.k(n) == K::ObjectDeclaration {
            if is_companion(f, n) {
                return;
            }
            for m in misnamed(f, n, name, self.ignore_overridden) {
                out.node(f, m, OBJECT_MESSAGE);
            }
            return;
        }
        if f.tree.k(n) == K::Class && is_interface(f, n) {
            return;
        }
        for m in misnamed(f, n, name, self.ignore_overridden) {
            out.node(f, m, CLASS_MESSAGE);
        }
        let companions: Vec<u32> = f.tree.child(n, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).filter(|&c| f.tree.k(c) == K::ObjectDeclaration && is_companion(f, c)).collect();
        for c in companions {
            for m in misnamed(f, c, name, self.ignore_overridden) {
                if f.tree.k(m) == K::Fun && is_factory(cx, m, n, name) != Some(false) {
                    continue;
                }
                out.node(f, m, CLASS_MESSAGE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's option, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. (The fixture test of every type rule runs the default options.)
    /// Needs `GREENLIGHT_TEST_CLASSPATH`, as that test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("member_name_equals_class_name::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/MemberNameEqualsClassName");
        for (name, allowed) in [("not-ignore-overridden", 3)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["MemberNameEqualsClassName".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["MemberNameEqualsClassName"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
