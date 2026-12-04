//! detekt `ComplexCondition` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/ComplexCondition.kt
//! Default options: {"allowedConditions": 3}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComplexCondition",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_conditions: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_conditions: 3 };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_conditions = cfg.int("allowedConditions", 3);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If, K::While, K::DoWhile]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `expression.condition`: the expression inside the parentheses. lintel's `Condition`
        // holds the parentheses too, PSI's does not; the finding is at the expression.
        let Some(cond) = tree.child(n, K::Condition) else { return };
        let Some(expr) = tree.first_child(cond) else { return };
        // `collectDescendantsOfType<KtBinaryExpression>` visits the condition itself as well as
        // what is inside it (lambdas and nested `if`s included), so every `&&` and `||` from the
        // condition down counts. An operator is a leaf, so counting `OperationRef`s is the same
        // as counting the binaries that own them.
        let mut operators: i64 = 0;
        for d in tree.descendants(cond) {
            if tree.k(d) == K::OperationRef && matches!(f.first_tok(d).kind, T::AndAnd | T::OrOr) {
                operators += 1;
            }
        }
        if operators == 0 {
            return;
        }
        let count = operators + 1;
        if count > self.allowed_conditions {
            out.node(
                f,
                expr,
                format!(
                    "This condition is too complex ({count}). The defined maximum number of allowed conditions is set to '{}'",
                    self.allowed_conditions
                ),
            );
        }
    }
}
