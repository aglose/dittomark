//! detekt's `ktlint-wrapper` rule set (`detekt-rules-ktlint-wrapper`), configured under
//! `ktlint:` in detekt YAML.
//!
//! Each wrapper rule delegates to gitt/greenlight's existing ported `standard:*` ktlint rule,
//! translating detekt's ruleset properties (`code_style`, `indentStyle`) and per-rule options into
//! the `.editorconfig` properties that the underlying ktlint rule reads, and mapping reported
//! byte offsets back to Kotlin PSI nodes so `@Suppress` / `@file:Suppress` work as in detekt.

use std::sync::Arc;

use crate::config::RuleConfig;
use crate::editorconfig::Props;
use crate::kotlin::{KtFile, T};
use crate::rules::{KtRule, Origin, Registry, RuleMeta, Severity, Sink, NO_SIG, SIG_NODE};

#[derive(Clone, Copy)]
struct Opts {
    indent_size: bool,
    max_line_length: bool,
    android_layout: bool,
    trailing_comma_call: bool,
    trailing_comma_decl: bool,
    param_threshold_arg_list: bool,
    when_break: bool,
    chain_count: bool,
    class_sig_max_params: bool,
    fn_sig_max_params: bool,
    fn_expr_body: Option<&'static str>,
    enum_casing: bool,
    final_newline: bool,
    arrow_indent: bool,
    ignore_backticked: bool,
    wildcard_packages: bool,
    const_style: bool,
}

const NONE: Opts = Opts {
    indent_size: false,
    max_line_length: false,
    android_layout: false,
    trailing_comma_call: false,
    trailing_comma_decl: false,
    param_threshold_arg_list: false,
    when_break: false,
    chain_count: false,
    class_sig_max_params: false,
    fn_sig_max_params: false,
    fn_expr_body: None,
    enum_casing: false,
    final_newline: false,
    arrow_indent: false,
    ignore_backticked: false,
    wildcard_packages: false,
    const_style: false,
};

struct Spec {
    ktlint_id: &'static str,
    opts: Opts,
}

macro_rules! ktlint_wrappers {
    ($(($id:ident, $kt:expr, $on:expr, $aliases:expr, $opts:expr)),* $(,)?) => {
        pub static METAS: &[RuleMeta] = &[
            $(RuleMeta {
                id: stringify!($id),
                origin: Origin::Detekt,
                set: "ktlint",
                default_active: $on,
                severity: Severity::Error,
                default_excludes: &[],
                aliases: $aliases,
            }),*
        ];

        static SPECS: &[Spec] = &[
            $(Spec { ktlint_id: $kt, opts: $opts }),*
        ];
    };
}

const INDENT: Opts = Opts { indent_size: true, ..NONE };
const WRAP: Opts = Opts { indent_size: true, max_line_length: true, ..NONE };
const MAX_LINE: Opts = Opts { max_line_length: true, ..NONE };

ktlint_wrappers! {
    (AnnotationOnSeparateLine, "standard:annotation", true, &[], INDENT),
    (AnnotationSpacing, "standard:annotation-spacing", true, &[], NONE),
    (ArgumentListWrapping, "standard:argument-list-wrapping", true, &[], Opts { indent_size: true, max_line_length: true, param_threshold_arg_list: true, ..NONE }),
    (BackingPropertyNaming, "standard:backing-property-naming", true, &[], NONE),
    (BinaryExpressionWrapping, "standard:binary-expression-wrapping", true, &[], WRAP),
    (BlankLineBeforeDeclaration, "standard:blank-line-before-declaration", false, &[], NONE),
    (BlankLineBetweenWhenConditions, "standard:blank-line-between-when-conditions", true, &[], Opts { when_break: true, ..NONE }),
    (BlockCommentInitialStarAlignment, "standard:block-comment-initial-star-alignment", true, &[], NONE),
    (ChainMethodContinuation, "standard:chain-method-continuation", false, &[], Opts { indent_size: true, max_line_length: true, chain_count: true, ..NONE }),
    (ChainWrapping, "standard:chain-wrapping", true, &[], INDENT),
    (ClassName, "standard:class-naming", false, &[], NONE),
    (ClassSignature, "standard:class-signature", true, &[], Opts { indent_size: true, max_line_length: true, class_sig_max_params: true, ..NONE }),
    (CommentSpacing, "standard:comment-spacing", true, &[], NONE),
    (CommentWrapping, "standard:comment-wrapping", true, &[], INDENT),
    (ConditionWrapping, "standard:condition-wrapping", false, &[], INDENT),
    (ContextParameterListWrapping, "standard:context-receiver-list-wrapping", true, &[], WRAP),
    (ContextReceiverListWrapping, "standard:context-receiver-list-wrapping", false, &[], WRAP),
    (ContextReceiverMapping, "standard:context-receiver-wrapping", true, &[], WRAP),
    (EnumEntryNameCase, "standard:enum-entry-name-case", true, &["EnumEntryName"], Opts { enum_casing: true, ..NONE }),
    (EnumWrapping, "standard:enum-wrapping", true, &[], INDENT),
    (ExpressionOperandWrapping, "standard:expression-operand-wrapping", false, &[], INDENT),
    (Filename, "standard:filename", true, &[], NONE),
    (FinalNewline, "standard:final-newline", true, &[], Opts { final_newline: true, ..NONE }),
    (FunKeywordSpacing, "standard:fun-keyword-spacing", true, &[], NONE),
    (FunctionExpressionBody, "standard:function-expression-body", true, &[], WRAP),
    (FunctionLiteral, "standard:function-literal", true, &[], WRAP),
    (FunctionName, "standard:function-naming", false, &[], NONE),
    (FunctionReturnTypeSpacing, "standard:function-return-type-spacing", true, &[], MAX_LINE),
    (FunctionSignature, "standard:function-signature", true, &[], Opts { indent_size: true, max_line_length: true, fn_sig_max_params: true, fn_expr_body: Some("default"), ..NONE }),
    (FunctionStartOfBodySpacing, "standard:function-start-of-body-spacing", true, &[], NONE),
    (FunctionTypeModifierSpacing, "standard:function-type-modifier-spacing", true, &[], NONE),
    (FunctionTypeReferenceSpacing, "standard:function-type-reference-spacing", true, &[], NONE),
    (IfElseBracing, "standard:if-else-bracing", false, &[], INDENT),
    (IfElseWrapping, "standard:if-else-wrapping", false, &[], INDENT),
    (ImportOrdering, "standard:import-ordering", true, &[], Opts { android_layout: true, ..NONE }),
    (Indentation, "standard:indent", true, &[], Opts { indent_size: true, arrow_indent: true, ..NONE }),
    (Kdoc, "standard:kdoc", true, &[], NONE),
    (KdocWrapping, "standard:kdoc-wrapping", true, &[], INDENT),
    (MaximumLineLength, "standard:max-line-length", true, &["MaxLineLength"], Opts { max_line_length: true, ignore_backticked: true, ..NONE }),
    (MixedConditionOperators, "standard:mixed-condition-operators", true, &[], NONE),
    (ModifierListSpacing, "standard:modifier-list-spacing", true, &[], INDENT),
    (ModifierOrdering, "standard:modifier-order", true, &[], NONE),
    (MultiLineIfElse, "standard:multiline-if-else", true, &[], INDENT),
    (MultilineExpressionWrapping, "standard:multiline-expression-wrapping", false, &[], Opts { indent_size: true, fn_expr_body: Some("multiline"), ..NONE }),
    (MultilineLoop, "standard:multiline-loop", true, &[], INDENT),
    (NoBlankLineBeforeRbrace, "standard:no-blank-line-before-rbrace", true, &[], NONE),
    (NoBlankLineInList, "standard:no-blank-line-in-list", false, &[], NONE),
    (NoBlankLinesInChainedMethodCalls, "standard:no-blank-lines-in-chained-method-calls", true, &[], NONE),
    (NoConsecutiveBlankLines, "standard:no-consecutive-blank-lines", true, &[], NONE),
    (NoConsecutiveComments, "standard:no-consecutive-comments", false, &[], NONE),
    (NoEmptyClassBody, "standard:no-empty-class-body", true, &[], NONE),
    (NoEmptyFile, "standard:no-empty-file", true, &[], NONE),
    (NoEmptyFirstLineInClassBody, "standard:no-empty-first-line-in-class-body", false, &[], INDENT),
    (NoEmptyFirstLineInMethodBlock, "standard:no-empty-first-line-in-method-block", true, &[], NONE),
    (NoLineBreakAfterElse, "standard:no-line-break-after-else", true, &[], NONE),
    (NoLineBreakBeforeAssignment, "standard:no-line-break-before-assignment", true, &[], NONE),
    (NoMultipleSpaces, "standard:no-multi-spaces", true, &[], NONE),
    (NoSemicolons, "standard:no-semi", true, &[], NONE),
    (NoSingleLineBlockComment, "standard:no-single-line-block-comment", false, &[], INDENT),
    (NoTrailingSpaces, "standard:no-trailing-spaces", true, &[], NONE),
    (NoUnitReturn, "standard:no-unit-return", true, &[], NONE),
    (NoUnusedImports, "standard:no-unused-imports", false, &[], NONE),
    (NoWildcardImports, "standard:no-wildcard-imports", true, &[], Opts { wildcard_packages: true, ..NONE }),
    (NullableTypeSpacing, "standard:nullable-type-spacing", true, &[], NONE),
    (PackageName, "standard:package-name", true, &[], NONE),
    (ParameterListSpacing, "standard:parameter-list-spacing", true, &[], MAX_LINE),
    (ParameterListWrapping, "standard:parameter-list-wrapping", true, &[], WRAP),
    (ParameterWrapping, "standard:parameter-wrapping", true, &[], WRAP),
    (PropertyName, "standard:property-naming", true, &[], Opts { const_style: true, ..NONE }),
    (PropertyWrapping, "standard:property-wrapping", true, &[], WRAP),
    (SpacingAroundAngleBrackets, "standard:spacing-around-angle-brackets", true, &[], NONE),
    (SpacingAroundColon, "standard:colon-spacing", true, &[], NONE),
    (SpacingAroundComma, "standard:comma-spacing", true, &[], NONE),
    (SpacingAroundCurly, "standard:curly-spacing", true, &[], INDENT),
    (SpacingAroundDot, "standard:dot-spacing", true, &[], NONE),
    (SpacingAroundDoubleColon, "standard:double-colon-spacing", true, &[], NONE),
    (SpacingAroundKeyword, "standard:keyword-spacing", true, &[], NONE),
    (SpacingAroundOperators, "standard:op-spacing", true, &[], NONE),
    (SpacingAroundParens, "standard:paren-spacing", true, &[], NONE),
    (SpacingAroundRangeOperator, "standard:range-spacing", true, &[], NONE),
    (SpacingAroundSquareBrackets, "standard:square-brackets-spacing", true, &[], NONE),
    (SpacingAroundUnaryOperator, "standard:unary-op-spacing", true, &[], NONE),
    (SpacingBetweenDeclarationsWithAnnotations, "standard:spacing-between-declarations-with-annotations", true, &[], NONE),
    (SpacingBetweenDeclarationsWithComments, "standard:spacing-between-declarations-with-comments", true, &[], NONE),
    (SpacingBetweenFunctionNameAndOpeningParenthesis, "standard:spacing-between-function-name-and-opening-parenthesis", true, &[], NONE),
    (StatementWrapping, "standard:statement-wrapping", true, &[], INDENT),
    (StringTemplate, "standard:string-template", true, &[], NONE),
    (StringTemplateIndent, "standard:string-template-indent", false, &[], INDENT),
    (ThenSpacing, "standard:then-spacing", true, &[], NONE),
    (TrailingCommaOnCallSite, "standard:trailing-comma-on-call-site", true, &[], Opts { trailing_comma_call: true, ..NONE }),
    (TrailingCommaOnDeclarationSite, "standard:trailing-comma-on-declaration-site", true, &[], Opts { trailing_comma_decl: true, ..NONE }),
    (TryCatchFinallySpacing, "standard:try-catch-finally-spacing", false, &[], INDENT),
    (TypeArgumentComment, "standard:type-argument-comment", true, &[], NONE),
    (TypeArgumentListSpacing, "standard:type-argument-list-spacing", true, &[], INDENT),
    (TypeParameterComment, "standard:type-parameter-comment", true, &[], NONE),
    (TypeParameterListSpacing, "standard:type-parameter-list-spacing", true, &[], INDENT),
    (UnnecessaryParenthesesBeforeTrailingLambda, "standard:unnecessary-parentheses-before-trailing-lambda", true, &[], NONE),
    (ValueArgumentComment, "standard:value-argument-comment", true, &[], NONE),
    (ValueParameterComment, "standard:value-parameter-comment", true, &[], NONE),
    (WhenEntryBracing, "standard:when-entry-bracing", false, &[], INDENT),
    (Wrapping, "standard:wrapping", true, &[], WRAP),
}

pub struct WrapperRule {
    meta: &'static RuleMeta,
    spec: &'static Spec,
    inner: Box<dyn KtRule>,
    props: Arc<Props>,
}

impl WrapperRule {
    fn new(meta: &'static RuleMeta, spec: &'static Spec) -> Option<Self> {
        let inner = crate::rules::ktlint::by_id(spec.ktlint_id)?;
        let mut r = WrapperRule { meta, spec, inner, props: Arc::new(Props::default()) };
        r.configure(&RuleConfig::empty());
        Some(r)
    }
}

impl KtRule for WrapperRule {
    fn meta(&self) -> &'static RuleMeta {
        self.meta
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let mut p = Props::default();
        // detekt's KtlintRule enables max-line-length execution so rules respecting line length see it as active.
        p.set("ktlint_standard_max-line-length", "enabled");

        let raw_style = cfg.str_opt("code_style").unwrap_or_else(|| cfg.set_str("code_style", "intellij_idea"));
        let is_android = raw_style.eq_ignore_ascii_case("android_studio") || raw_style.eq_ignore_ascii_case("android");
        let ec_style = if raw_style.eq_ignore_ascii_case("android") { "android_studio" } else { raw_style.as_str() };
        p.set("ktlint_code_style", ec_style);

        let indent_style = cfg.str_opt("indentStyle").unwrap_or_else(|| cfg.set_str("indentStyle", "space"));
        p.set("indent_style", &indent_style);

        let o = &self.spec.opts;
        if o.indent_size {
            p.set("indent_size", &cfg.str("indentSize", "4"));
        }
        if o.max_line_length {
            let v = match cfg.str_opt("maxLineLength") {
                Some(s) => {
                    if s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("unset") || s.trim().parse::<i64>().is_ok_and(|n| n <= 0) {
                        "off".to_string()
                    } else {
                        s
                    }
                }
                None => (if is_android { "100" } else { "120" }).to_string(),
            };
            p.set("max_line_length", &v);
        }
        if o.android_layout {
            let v = cfg.str_opt("layout").unwrap_or_else(|| (if is_android { "*" } else { "*,java.**,javax.**,kotlin.**,^" }).to_string());
            p.set("ij_kotlin_imports_layout", &v);
        }
        if o.trailing_comma_call {
            let v = cfg.str_opt("useTrailingCommaOnCallSite").unwrap_or_else(|| (!is_android).to_string());
            p.set("ij_kotlin_allow_trailing_comma_on_call_site", &v);
        }
        if o.trailing_comma_decl {
            let v = cfg.str_opt("useTrailingCommaOnDeclarationSite").unwrap_or_else(|| (!is_android).to_string());
            p.set("ij_kotlin_allow_trailing_comma", &v);
        }
        if o.param_threshold_arg_list {
            p.set("ktlint_argument_list_wrapping_ignore_when_parameter_count_greater_or_equal_than", &cfg.str("ignoreRuleParameterThreshold", "8"));
        }
        if o.when_break {
            p.set("ij_kotlin_line_break_after_multiline_when_entry", &cfg.str("lineBreakAfterWhenEntries", "true"));
        }
        if o.chain_count {
            p.set(
                "ktlint_chain_method_rule_force_multiline_when_chain_operator_count_greater_or_equal_than",
                &cfg.str("forceMultilineWhenChainOperatorCountGreaterOrEqualThan", "4"),
            );
        }
        if o.class_sig_max_params {
            p.set(
                "ktlint_class_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than",
                &cfg.str("forceMultilineWhenParameterCountGreaterOrEqualThan", "unset"),
            );
        }
        if o.fn_sig_max_params {
            p.set(
                "ktlint_function_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than",
                &cfg.str("forceMultilineWhenParameterCountGreaterOrEqualThan", "2147483647"),
            );
        }
        if let Some(def) = o.fn_expr_body {
            p.set("ktlint_function_signature_body_expression_wrapping", &cfg.str("functionBodyExpressionWrapping", def));
        }
        if o.enum_casing {
            p.set("ktlint_enum_entry_name_casing", &cfg.str("enumEntryNameCasing", "upper_or_camel_cases"));
        }
        if o.final_newline {
            p.set("insert_final_newline", &cfg.str("insertFinalNewLine", "true"));
        }
        if o.arrow_indent {
            p.set("ij_kotlin_indent_before_arrow_on_new_line", &cfg.str("indentWhenArrowOnNewLine", "false"));
        }
        if o.ignore_backticked {
            p.set("ktlint_ignore_back_ticked_identifier", &cfg.str("ignoreBackTickedIdentifier", "false"));
        }
        if o.wildcard_packages {
            p.set("ij_kotlin_packages_to_use_import_on_demand", &cfg.str("packagesToUseImportOnDemandProperty", "java.util.*,kotlinx.android.synthetic.**"));
        }
        if o.const_style {
            p.set("ktlint_property_naming_constant_naming", &cfg.str("constantNamingStyle", "screaming_snake_case"));
        }
        self.props = Arc::new(p);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let saved = out.ktlint.replace(Arc::clone(&self.props));
        let start = out.raw.len();

        self.inner.file(f, out);
        let ks = self.inner.kinds();
        if !ks.is_empty() {
            for n in 0..f.tree.kind.len() as u32 {
                if ks.contains(&f.tree.k(n)) {
                    let before = out.raw.len();
                    self.inner.node(f, n, out);
                    // detekt 2.0.0-alpha.5/alpha.6 name the finding by the node being visited.
                    for r in out.raw[before..].iter_mut().filter(|r| r.alt == NO_SIG) {
                        r.alt = (SIG_NODE, n);
                    }
                }
            }
        }
        let ts = self.inner.tokens();
        let wants_gaps = self.inner.wants_gaps();
        if !ts.is_empty() || wants_gaps {
            let mut prev_end = 0u32;
            for (ti, tok) in f.toks().iter().enumerate() {
                if wants_gaps && tok.start > prev_end {
                    self.inner.gap(f, ti as u32, prev_end, tok.start, out);
                }
                if !ts.is_empty() && ts.contains(&tok.kind) {
                    let before = out.raw.len();
                    self.inner.token(f, ti as u32, out);
                    for r in out.raw[before..].iter_mut().filter(|r| r.alt == NO_SIG) {
                        r.alt = (tok.start, tok.end);
                    }
                }
                prev_end = tok.end;
            }
        }

        out.ktlint = saved;
        let indent = self.spec.ktlint_id == "standard:indent";
        for r in &mut out.raw[start..] {
            if indent && r.alt == NO_SIG {
                r.alt = indent_visited(f, r.off);
            }
            // A rule that looks at the comments between tokens visits the comment it reports at.
            if wants_gaps && r.alt == NO_SIG {
                let comments = &f.lexed.comments;
                if let Some(c) = comments.get(comments.partition_point(|c| c.start < r.off)).filter(|c| c.start == r.off) {
                    r.alt = (c.start, c.end);
                }
            }
            r.node = node_at_offset(f, r.off);
            if r.sig == NO_SIG {
                r.sig = sig_span_at_offset(f, r.off);
            }
            // A doc comment is an element of the declaration it is bound to, and its `/**`, text,
            // asterisks and `*/` are leaves of their own: `findElementAt(offset)` is one of those,
            // inside the declaration.
            let comments = &f.lexed.comments;
            let ci = comments.partition_point(|c| c.end <= r.off);
            if let Some(c) = comments.get(ci).filter(|c| c.kind == crate::kotlin::CommentKind::KDoc && c.start <= r.off) {
                if let Some(owner) = crate::rules::psi::kdoc_owner(f, ci) {
                    r.node = owner;
                }
                if r.sig == (c.start, c.end) {
                    let off = r.off;
                    if let Some(leaf) = crate::kotlin::kdoc::tokens(f.src, c.start, c.end, |toks| toks.iter().find(|t| t.start <= off && off < t.end).map(|t| (t.start, t.end))) {
                        r.sig = leaf;
                    }
                }
            }
        }
    }
}

fn node_at_tok(f: &KtFile, ti: u32) -> u32 {
    let mut cur = 0u32;
    loop {
        let mut next = None;
        for c in f.tree.children(cur) {
            if f.tree.tok_start[c as usize] <= ti && ti < f.tree.tok_end[c as usize] {
                next = Some(c);
                break;
            }
        }
        match next {
            Some(c) => cur = c,
            None => return cur,
        }
    }
}

fn node_at_offset(f: &KtFile, off: u32) -> u32 {
    if f.tree.kind.is_empty() {
        return 0;
    }
    let toks = f.toks();
    let ti = toks.partition_point(|t| t.end <= off);
    let Some(tok) = toks.get(ti) else {
        return 0;
    };
    if tok.kind == T::Eof {
        return 0;
    }
    let ti = ti as u32;
    if tok.start <= off && off < tok.end {
        return node_at_tok(f, ti);
    }
    if ti == 0 {
        return 0;
    }
    let mut cur = node_at_tok(f, ti - 1);
    while f.tree.tok_end[cur as usize] <= ti {
        match f.tree.parent_of(cur) {
            Some(p) => cur = p,
            None => return 0,
        }
    }
    cur
}

/// The node ktlint's indent rule was visiting when it emitted at `off`: the file, for white space
/// it starts with; the last literal entry before a string's closing quotes, for a finding inside
/// the string; otherwise the white space (holding a line break) that is the line's indentation.
fn indent_visited(f: &KtFile, off: u32) -> (u32, u32) {
    let tree = f.tree;
    let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    if off <= bom {
        return (SIG_NODE, 0);
    }
    let n = node_at_offset(f, off);
    let mut s = Some(n);
    while let Some(x) = s {
        if tree.k(x) == crate::kotlin::K::StringTemplate {
            if let Some(e) = tree.children(x).filter(|&c| tree.k(c) == crate::kotlin::K::LiteralStringEntry).last() {
                return (SIG_NODE, e);
            }
            break;
        }
        s = tree.parent_of(x);
    }
    let ws = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
    if f.src.get(off as usize).is_some_and(|&b| ws(b)) {
        return sig_span_at_offset(f, off);
    }
    if f.src.get(off as usize - 1).is_some_and(|&b| ws(b)) {
        return sig_span_at_offset(f, off - 1);
    }
    NO_SIG
}

fn sig_span_at_offset(f: &KtFile, off: u32) -> (u32, u32) {
    let toks = f.toks();
    let ti = toks.partition_point(|t| t.end <= off);
    if let Some(t) = toks.get(ti) {
        if t.kind != T::Eof && t.start <= off && off < t.end {
            return (t.start, t.end);
        }
    }
    let ci = f.lexed.comments.partition_point(|c| c.end <= off);
    if let Some(c) = f.lexed.comments.get(ci) {
        if c.start <= off && off < c.end {
            return (c.start, c.end);
        }
    }
    // White space: `findElementAt(offset)` is the `PsiWhiteSpace` there, the whole run between the
    // token or comment before it and the one after, and a baseline names the finding by its text
    // (one space, once detekt has collapsed it).
    let mut start = if ti == 0 { 0 } else { toks[ti - 1].end };
    if ci > 0 {
        start = start.max(f.lexed.comments[ci - 1].end);
    }
    let mut end = toks.get(ti).map_or(f.src.len() as u32, |t| t.start);
    if let Some(c) = f.lexed.comments.get(ci) {
        end = end.min(c.start);
    }
    if start <= off && off < end {
        return (start, end);
    }
    NO_SIG
}

pub fn known() -> Vec<(&'static RuleMeta, bool)> {
    METAS.iter().map(|m| (m, true)).collect()
}

pub fn register(r: &mut Registry) {
    for (meta, spec) in METAS.iter().zip(SPECS.iter()) {
        if let Some(w) = WrapperRule::new(meta, spec) {
            r.kt.push(Box::new(w) as Box<dyn KtRule>);
        }
    }
}
