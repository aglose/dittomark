//! detekt `TooGenericExceptionCaught` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/TooGenericExceptionCaught.kt
//! Default options: {"exceptionNames": ["ArrayIndexOutOfBoundsException", "Error", "Exception", "IllegalMonitorStateException", "IndexOutOfBoundsException", "NullPointerException", "RuntimeException", "Throwable"], "allowedExceptionNameRegex": "_|(ignore|expected).*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "TooGenericExceptionCaught",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    exception_names: Vec<String>,
    /// `None` when the pattern uses syntax lintel's matcher does not have: no name is allowed then.
    allowed_exception_name: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { exception_names: Vec::new(), allowed_exception_name: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "The caught exception is too generic. Prefer catching specific exceptions to the case that is currently handled.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.exception_names = cfg.list(
            "exceptionNames",
            &[
                "ArrayIndexOutOfBoundsException",
                "Error",
                "Exception",
                "IllegalMonitorStateException",
                "IndexOutOfBoundsException",
                "NullPointerException",
                "RuntimeException",
                "Throwable",
            ],
        );
        self.allowed_exception_name = Regex::new(&cfg.str("allowedExceptionNameRegex", "_|(ignore|expected).*")).ok();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Catch]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `catchParameter`: the parameter, if there is exactly one.
        let Some(list) = tree.child(n, K::ValueParameterList) else { return };
        let mut params = tree.children(list).filter(|&p| tree.k(p) == K::ValueParameter);
        let (Some(param), None) = (params.next(), params.next()) else { return };
        // The type as written: `kotlin.Exception` and `Exception?` are not `Exception`.
        let Some(ty) = tree.child(param, K::TypeReference) else { return };
        let ty = f.text(ty);
        if !self.exception_names.iter().any(|e| e.as_bytes() == ty) {
            return;
        }
        if let (Some(re), Some(name)) = (&self.allowed_exception_name, f.name(param)) {
            if std::str::from_utf8(name).map_or(false, |name| re.matches(name)) {
                return;
            }
        }
        out.at(param, parameter_start(f, param), MSG);
    }
}

/// Where the compiler's tree says a parameter starts: at its doc comment, if it has one (plain
/// comments are not bound to parameters).
fn parameter_start(f: &KtFile, param: u32) -> u32 {
    let first = f.span(param).0;
    let t = f.tree.tok_start[param as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    comments[lo..hi].iter().rev().find(|c| c.kind == CommentKind::KDoc).map_or(first, |c| c.start)
}
