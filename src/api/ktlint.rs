//! Custom ktlint rules: token/comment/whitespace + `.editorconfig` property API.

use crate::editorconfig::Props;
use crate::kotlin::token::{Comment, Tok};
use crate::kotlin::KtFile;
use crate::rules::ktlint::{CodeStyle, EcView};
use crate::rules::{LintCheck, RuleMeta, Sink};

/// Context passed to [`KtlintRule::check`] for one Kotlin file.
pub struct KtlintContext<'c, 'f> {
    f: &'c KtFile<'f>,
    props: &'c Props,
    out: &'c mut Sink,
    meta: &'static RuleMeta,
}

impl<'c, 'f> KtlintContext<'c, 'f> {
    /// The parsed Kotlin file.
    pub fn file(&self) -> &'c KtFile<'f> {
        self.f
    }

    /// Raw UTF-8 source bytes.
    pub fn src(&self) -> &'f [u8] {
        self.f.src
    }

    /// Lexed tokens (including synthetic EOF at the end).
    pub fn toks(&self) -> &'f [Tok] {
        self.f.toks()
    }

    /// Lexed comments in source order.
    pub fn comments(&self) -> &'f [Comment] {
        &self.f.lexed.comments
    }

    /// The resolved `.editorconfig` properties for this file.
    pub fn props(&self) -> &'c Props {
        self.props
    }

    /// Read one `.editorconfig` property (`None` when unset or `unset`).
    pub fn prop(&self, key: &str) -> Option<&'c str> {
        self.props.get(key)
    }

    /// Read a boolean `.editorconfig` property (`true`/`false`), else `default`.
    pub fn bool_prop(&self, key: &str, default: bool) -> bool {
        EcView { props: self.props }.bool(key, default)
    }

    /// Read an integer `.editorconfig` property, else `default`.
    pub fn int_prop(&self, key: &str, default: i32) -> i32 {
        self.props.get(key).and_then(|v| v.parse::<i32>().ok()).unwrap_or(default)
    }

    pub fn code_style(&self) -> CodeStyle {
        EcView { props: self.props }.code_style()
    }

    pub fn indent_size(&self) -> i32 {
        EcView { props: self.props }.indent_size()
    }

    pub fn max_line_length(&self) -> i32 {
        EcView { props: self.props }.max_line_length()
    }

    /// Report a ktlint finding at byte offset `offset`.
    pub fn report(&mut self, offset: u32, message: impl Into<String>) {
        self.out.report(self.meta, u32::MAX, offset, message);
    }
}

/// A custom ktlint rule operating on tokens, comments, and `.editorconfig` properties.
pub trait KtlintRule: Send + Sync {
    fn meta(&self) -> &'static RuleMeta;
    fn check(&self, cx: &mut KtlintContext<'_, '_>);
}

struct KtlintRuleCheck<R> {
    rule: R,
    issues: &'static [&'static RuleMeta],
}

/// Wrap a [`KtlintRule`] into a check for `registry.checks.push(ktlint_rule(r))`.
pub fn ktlint_rule<R: KtlintRule + 'static>(rule: R) -> Box<dyn LintCheck> {
    let meta = rule.meta();
    let issues: &'static [&'static RuleMeta] = Box::leak(Box::new([meta]));
    Box::new(KtlintRuleCheck { rule, issues })
}

static EMPTY_PROPS: std::sync::OnceLock<Props> = std::sync::OnceLock::new();

impl<R: KtlintRule + 'static> LintCheck for KtlintRuleCheck<R> {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        self.issues
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let meta = self.issues[0];
        let owned = out.ktlint.clone();
        let props = owned.as_deref().unwrap_or_else(|| EMPTY_PROPS.get_or_init(Props::default));
        if !crate::rules::ktlint::enabled_with_default(props, meta.id, meta.default_active) {
            return;
        }
        let mut cx = KtlintContext { f, props, out, meta };
        self.rule.check(&mut cx);
    }
}
