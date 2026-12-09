//! detekt `LambdaParameterNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/LambdaParameterNaming.kt
//! Default options: {"parameterPattern": "[a-z][A-Za-z0-9]*|_"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LambdaParameterNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_PARAMETER_PATTERN: &str = "[a-z][A-Za-z0-9]*|_";

/// `[a-z][A-Za-z0-9]*|_`, over the identifier's bytes.
fn default_parameter(name: &[u8]) -> bool {
    match name {
        b"_" => true,
        [first, rest @ ..] => first.is_ascii_lowercase() && rest.iter().all(|c| c.is_ascii_alphanumeric()),
        [] => false,
    }
}

/// A pattern option. detekt's default is matched by hand over the name's bytes; any other
/// pattern goes through the regex matcher.
struct Pattern {
    text: String,
    fast: Option<fn(&[u8]) -> bool>,
    regex: Option<Regex>,
}

impl Pattern {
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
    parameter_pattern: Pattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { parameter_pattern: Pattern { text: String::new(), fast: None, regex: None } };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// One named declaration of a lambda's parameter list: a parameter, or an entry of a
    /// destructured one.
    fn check(&self, f: &KtFile, decl: u32, out: &mut Sink) {
        let Some(name) = f.name_node(decl) else { return };
        // `nameIdentifier.text`: the identifier as written, backticks included.
        if !self.parameter_pattern.matches(f.text(name)) {
            // `Entity.from(nameIdentifier)`: at the identifier, about the declaration it names.
            let (ns, ne) = f.span(name);
            out.at(decl, ns, format!("Lambda parameter names should match the pattern: {}", self.parameter_pattern.text));
            out.sig_span(ns, ne);
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.parameter_pattern =
            Pattern::new(cfg, "parameterPattern", DEFAULT_PARAMETER_PATTERN, default_parameter);
    }

    fn kinds(&self) -> &'static [K] {
        // `KtLambdaExpression.valueParameters` are its function literal's.
        &[K::FunctionLiteral]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // (A lambda's parameters take no annotation or modifier: with one before the arrow,
        // `{ @Ann x -> … }`, the compiler's parser, and so greenlight's, makes no parameter list.)
        let Some(list) = tree.child(n, K::ValueParameterList) else { return };
        for p in tree.children(list) {
            if tree.k(p) != K::ValueParameter {
                continue;
            }
            // `destructuringDeclaration?.entries ?: listOf(this)`
            match tree.child(p, K::DestructuringDeclaration) {
                Some(d) => {
                    for e in tree.children(d) {
                        if tree.k(e) == K::DestructuringEntry {
                            self.check(f, e, out);
                        }
                    }
                }
                None => self.check(f, p, out),
            }
        }
    }
}
