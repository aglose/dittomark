//! detekt `ThrowingExceptionsWithoutMessageOrCause` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ThrowingExceptionsWithoutMessageOrCause.kt
//! Default options: {"exceptions": ["ArrayIndexOutOfBoundsException", "Exception", "IllegalArgumentException", "IllegalMonitorStateException", "IllegalStateException", "IndexOutOfBoundsException", "NullPointerException", "RuntimeException", "Throwable"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ThrowingExceptionsWithoutMessageOrCause",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    exceptions: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { exceptions: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "A call to the default constructor of an exception was detected. \
Instead one of the constructor overloads should be called. \
This allows to provide more meaningful exceptions.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.exceptions = cfg.list(
            "exceptions",
            &[
                "ArrayIndexOutOfBoundsException",
                "Exception",
                "IllegalArgumentException",
                "IllegalMonitorStateException",
                "IllegalStateException",
                "IndexOutOfBoundsException",
                "NullPointerException",
                "RuntimeException",
                "Throwable",
            ],
        );
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = tree.first_child(n) else { return };
        let text = f.text(callee);
        if !self.exceptions.iter().any(|e| e.as_bytes() == text) {
            return;
        }
        // Any call of that name, thrown or not, with no argument in parentheses and no trailing
        // lambda.
        let has_args = tree.children(n).any(|c| match tree.k(c) {
            K::ValueArgumentList => tree.children(c).any(|a| tree.k(a) == K::ValueArgument),
            K::LambdaArgument => true,
            _ => false,
        });
        if !has_args {
            out.node(f, n, MSG);
        }
    }
}
