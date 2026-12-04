//! detekt `DoubleNegativeLambda` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DoubleNegativeLambda.kt
//! Default options: {"negativeFunctions": [{"reason": "Use `takeIf` instead.", "value": "takeUnless"}, {"reason": "Use `all` instead.", "value": "none"}], "negativeFunctionNameParts": ["not", "non"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DoubleNegativeLambda",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// A function that can form a double negative with its lambda, and what to use instead.
struct NegativeFunction {
    name: String,
    recommendation: Option<String>,
}

pub struct Rule {
    negative_functions: Vec<NegativeFunction>,
    negative_function_name_parts: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { negative_functions: Vec::new(), negative_function_name_parts: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const DEFAULT_NEGATIVE_FUNCTIONS: &[(&str, &str)] = &[("takeUnless", "Use `takeIf` instead."), ("none", "Use `all` instead.")];

impl Rule {
    /// detekt's test of a call inside the lambda: its text is `not()`, or one of the pieces its
    /// text falls into when cut wherever a lower-case ASCII letter meets an upper-case one is,
    /// lower-cased, a configured name part.
    ///
    /// Quirk: the text is the whole call, arguments and trailing lambda included, so the pieces
    /// are not only pieces of the function's name. `isNotEmpty()` matches through its piece
    /// `Not`; so does `foo(isNotEmpty)`, and any call that merely contains such a call
    /// (`filter { it.isNotEmpty() }`), which is then listed next to it. And the last piece of
    /// the name carries the argument list, so `isNot()` does not match (`Not()` is not `not`).
    fn is_negative_call(&self, text: &[u8]) -> bool {
        if text == b"not()" {
            return true;
        }
        let mut start = 0;
        for i in 1..text.len() {
            if text[i - 1].is_ascii_lowercase() && text[i].is_ascii_uppercase() {
                if self.is_name_part(&text[start..i]) {
                    return true;
                }
                start = i;
            }
        }
        self.is_name_part(&text[start..])
    }

    fn is_name_part(&self, piece: &[u8]) -> bool {
        self.negative_function_name_parts.iter().any(|part| {
            let part = part.as_bytes();
            if piece.is_ascii() {
                piece.len() == part.len() && piece.iter().zip(part).all(|(a, b)| a.to_ascii_lowercase() == *b)
            } else {
                String::from_utf8_lossy(piece).to_lowercase().as_bytes() == part
            }
        })
    }
}

/// Whether a token is one of detekt's negation operators: `!`, `!=`, `!==`, `!in`, `!is`.
#[inline]
fn is_negation(kind: T) -> bool {
    matches!(kind, T::Excl | T::ExclEq | T::ExclEqEq | T::NotIn | T::NotIs)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // A function's recommendation is the `reason` of its entry in the configuration, which
        // `RuleConfig` cannot give: `list` returns the entries' values alone. Until it can, a
        // configured function takes the recommendation detekt's default configuration has for
        // that name, and none otherwise ("Rewrite in the positive."). That is right for a
        // configuration that leaves the option out or repeats the defaults, and for added
        // entries without a reason. It is wrong, in the message's last sentence only, where the
        // configuration gives a reason of its own, or lists `takeUnless` or `none` without one.
        let default_names: Vec<&str> = DEFAULT_NEGATIVE_FUNCTIONS.iter().map(|d| d.0).collect();
        self.negative_functions = cfg
            .list("negativeFunctions", &default_names)
            .into_iter()
            .map(|name| {
                let recommendation = DEFAULT_NEGATIVE_FUNCTIONS.iter().find(|d| d.0 == name).map(|d| d.1.to_string());
                NegativeFunction { name, recommendation }
            })
            .collect();
        self.negative_function_name_parts = cfg.list("negativeFunctionNameParts", &["not", "non"]);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The callee is the call's first child; its text is compared as written.
        let Some(callee) = tree.first_child(n).filter(|&c| is_expression(tree.k(c))) else { return };
        let callee = f.text(callee);
        let Some(function) = self.negative_functions.iter().find(|nf| nf.name.as_bytes() == callee) else { return };
        // A trailing lambda; one passed in parentheses is not looked at.
        let Some(lambda) = tree.child(n, K::LambdaArgument) else { return };

        // Every negation inside the lambda, nested lambdas included: operators and calls. The
        // message lists them in the order the compiler's tree visitor reaches them, which is
        // children before their parent: a call comes after everything inside it.
        let mut found: Vec<(u32, std::cmp::Reverse<u32>, &str)> = Vec::new();
        for d in tree.descendants(lambda) {
            match tree.k(d) {
                K::OperationRef if is_negation(f.first_tok(d).kind) => found.push((tree.end[d as usize], std::cmp::Reverse(d), f.text_str(d))),
                // `!in` as a `when` condition has an operation reference in the compiler's tree
                // (`!is` as one has not); lintel's tree has no node for it. It would be the
                // condition's first child.
                K::WhenConditionInRange if f.first_tok(d).kind == T::NotIn => {
                    let t = f.first_tok(d);
                    found.push((d + 1, std::cmp::Reverse(d), std::str::from_utf8(t.text(f.src)).unwrap_or("")));
                }
                K::Call if self.is_negative_call(f.text(d)) => found.push((tree.end[d as usize], std::cmp::Reverse(d), f.text_str(d))),
                _ => {}
            }
        }
        if found.is_empty() {
            return;
        }
        found.sort_unstable_by_key(|e| (e.0, e.1));

        let mut msg = String::from("Double negative through using ");
        for (i, e) in found.iter().enumerate() {
            if i > 0 {
                msg.push_str(", ");
            }
            msg.push('`');
            msg.push_str(e.2);
            msg.push('`');
        }
        msg.push_str(" inside a `");
        msg.push_str(&function.name);
        msg.push_str("` lambda. ");
        msg.push_str(function.recommendation.as_deref().unwrap_or("Rewrite in the positive."));
        out.node(f, n, msg);
    }
}
