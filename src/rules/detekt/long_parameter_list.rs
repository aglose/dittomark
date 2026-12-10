//! detekt `LongParameterList` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/LongParameterList.kt
//! Default options: {"allowedFunctionParameters": 5, "allowedConstructorParameters": 6,
//! "ignoreDefaultParameters": false, "ignoreDataClasses": true, "ignoreAnnotatedParameter": []}
//!
//! Syntax, but for one thing. detekt marks the rule as needing analysis only because
//! `ignoreAnnotatedParameter` names an annotation by what the compiler resolves it to
//! (`AnnotationExcluder(file, regexes, fullAnalysis = true)`). With that list empty, the default,
//! the rule is a plain first-pass rule (`node`); with a list, it is a second-pass rule
//! (`sem_file`) and asks the resolver for the class of every annotation on a parameter:
//!
//! - resolved to a class: the names are `package.Relative` and each suffix of `Relative`
//!   (`a.b.Outer.Inner`: `a.b.Outer.Inner`, `Outer.Inner`, `Inner`), matched against the patterns
//!   (a `.` is a literal dot, a `*` is `.*`, the whole name must match). The package is taken to
//!   end where the first capitalised segment starts;
//! - unknown: detekt may have resolved it or guessed from the imports (`FullQualifiedNameGuesser`);
//!   which, this code cannot tell, so the parameter is left out of the count, which never adds a
//!   finding. When detekt really did guess, that is a miss.
//!
//! What detekt visits matters: `visitNamedFunction` and the two constructor visits do not call
//! `super`, so nothing inside a function (named or anonymous) or a constructor is visited: not a
//! local function, not a class declared in a body or in a default value.

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LongParameterList",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_function_parameters: i64,
    allowed_constructor_parameters: i64,
    ignore_default_parameters: bool,
    ignore_data_classes: bool,
    ignore_annotated_parameter: Vec<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_function_parameters: 5, allowed_constructor_parameters: 6, ignore_default_parameters: false, ignore_data_classes: true, ignore_annotated_parameter: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Whether detekt's visitor reaches the node: it does not go into a function or a constructor.
fn is_visited(f: &KtFile, n: u32) -> bool {
    f.tree.ancestor(n, &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]).is_none()
}

/// The names detekt matches the patterns against for a class: `pkg.Relative` and every suffix of
/// `Relative`.
fn class_names(pkg: &str, relative: &str) -> Vec<String> {
    let mut out = vec![format!("{pkg}.{relative}")];
    let parts: Vec<&str> = relative.split('.').collect();
    for i in (0..parts.len()).rev() {
        out.push(parts[i..].join("."));
    }
    out
}

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

impl Rule {
    fn excluded(&self, names: &[String]) -> bool {
        names.iter().any(|n| self.ignore_annotated_parameter.iter().any(|r| r.matches(n)))
    }

    /// `AnnotationExcluder.shouldExclude` for a parameter. Unknown counts as excluded.
    fn is_ignored(&self, cx: &mut Sem, param: u32) -> bool {
        let f = cx.f;
        for entry in f.annotations(param) {
            let Some(tr) = f.tree.child(entry, K::TypeReference) else { continue };
            match cx.type_of_ref(tr) {
                Ty::Class { fq, .. } => {
                    let segs: Vec<&str> = fq.split('.').collect();
                    let at = segs.iter().position(|s| s.chars().next().is_some_and(|c| c.is_uppercase())).unwrap_or(segs.len().saturating_sub(1));
                    if self.excluded(&class_names(&segs[..at].join("."), &segs[at..].join("."))) {
                        return true;
                    }
                }
                _ => return true,
            }
        }
        false
    }

    fn check(&self, f: &KtFile, n: u32, ignored: &mut dyn FnMut(u32) -> bool, out: &mut Sink) {
        let (limit, identifier) = match f.tree.k(n) {
            K::Fun => {
                if is_override(f, n) {
                    return;
                }
                let name = f.name(n).map(|b| String::from_utf8_lossy(unquote(b)).into_owned()).unwrap_or_else(|| "<no name provided>".into());
                (self.allowed_function_parameters, format!("function {name}"))
            }
            _ => {
                // `getContainingClassOrObject()`: for a secondary constructor, the class around its body.
                let owner = f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration]);
                if owner.is_some_and(|o| f.tree.k(o) == K::Class && self.ignore_data_classes && f.has_modifier(o, Soft::Data)) {
                    return;
                }
                (self.allowed_constructor_parameters, "constructor".to_string())
            }
        };
        let Some(list) = f.tree.child(n, K::ValueParameterList) else { return };
        let params: Vec<u32> = f.tree.children(list).filter(|&c| f.tree.k(c) == K::ValueParameter).collect();
        let mut count = 0i64;
        for &p in &params {
            if self.ignore_default_parameters && f.own_token(p, T::Eq).is_some() {
                continue;
            }
            if !self.ignore_annotated_parameter.is_empty() && ignored(p) {
                continue;
            }
            count += 1;
        }
        if count <= limit {
            return;
        }
        let mut printed = Vec::new();
        for &p in &params {
            let Some(name) = f.name(p) else { return };
            let ty = f.tree.child(p, K::TypeReference).map(|t| f.text_str(t)).unwrap_or("null");
            printed.push(format!("{}: {}", String::from_utf8_lossy(unquote(name)), ty));
        }
        out.node(f, list, format!("The {identifier}({}) has too many parameters. The current maximum allowed parameters are {limit}.", printed.join(", ")));
        // `Entity.from(parameterList, function)`: reported at the list, named in a baseline by the
        // function or constructor.
        out.sig_node(n);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_function_parameters = cfg.int("allowedFunctionParameters", 5);
        self.allowed_constructor_parameters = cfg.int("allowedConstructorParameters", 6);
        self.ignore_default_parameters = cfg.bool("ignoreDefaultParameters", false);
        self.ignore_data_classes = cfg.bool("ignoreDataClasses", true);
        // `replace(".", "\\.").replace("*", ".*")`, then `toRegex()` and `matches`.
        self.ignore_annotated_parameter = cfg.list("ignoreAnnotatedParameter", &[]).iter().filter_map(|p| Regex::new(&p.replace('.', "\\.").replace('*', ".*")).ok()).collect();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if self.ignore_annotated_parameter.is_empty() && is_visited(f, n) {
            self.check(f, n, &mut |_| false, out);
        }
    }

    fn wants_sem_file(&self) -> bool {
        !self.ignore_annotated_parameter.is_empty()
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        for n in 0..f.tree.len() {
            if matches!(f.tree.k(n), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor) && is_visited(f, n) {
                self.check(f, n, &mut |p| self.is_ignored(cx, p), out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's options, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. (The fixture test of every type rule runs the default options.)
    /// `annotated` sets `ignoreAnnotatedParameter`, so it runs the resolver; it misses the one
    /// parameter whose annotation names nothing that resolves, which detekt guesses the name of
    /// from the imports. Needs `GREENLIGHT_TEST_CLASSPATH`.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("long_parameter_list::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/LongParameterList");
        for (name, allowed) in [("small", 0), ("annotated", 1), ("options", 0)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["LongParameterList".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["LongParameterList"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
