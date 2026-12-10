//! ktlint fix mode (step 1, #23): byte-exact autofix for standard ktlint rules.
//!
//! Applies non-overlapping byte-range [`Edit`]s in a bounded convergence loop, respecting
//! `.editorconfig` rule execution (`ktlint = disabled`, `ktlint_standard_<rule> = disabled`,
//! `insert_final_newline`, etc.) and `@Suppress` / formatter tags (`Suppressions::of`).
//! Files with syntax errors or rejected by the Kotlin compiler are never modified.

use super::{compiler_rejects, enabled, EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::token::CommentKind;
use crate::kotlin::{KtFile, KtWorkspace, K, T};

/// A byte-range replacement in a UTF-8 source buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

/// The outcome of running ktlint fix mode on a single file.
#[derive(Clone, Debug)]
pub struct FixResult {
    pub output: String,
    pub changed: bool,
    pub edits_applied: usize,
    pub passes: u32,
}

/// Apply non-overlapping edits in a single pass. Overlapping edits after the first are skipped
/// (to be picked up on the next convergence pass).
pub fn apply_edits(src: &str, mut edits: Vec<Edit>) -> Option<(String, usize)> {
    edits.retain(|e| {
        e.start <= e.end
            && e.end <= src.len()
            && src.is_char_boundary(e.start)
            && src.is_char_boundary(e.end)
            && src.get(e.start..e.end) != Some(e.replacement.as_str())
    });
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|e| (e.start, e.end));
    let mut out = String::with_capacity(src.len());
    let mut cursor = 0usize;
    let mut applied = 0usize;
    for e in edits {
        if e.start < cursor {
            continue;
        }
        out.push_str(&src[cursor..e.start]);
        out.push_str(&e.replacement);
        cursor = e.end;
        applied += 1;
    }
    if applied == 0 {
        return None;
    }
    out.push_str(&src[cursor..]);
    Some((out, applied))
}

fn rule_active(props: &Props, only: &[String], id: &str) -> bool {
    if !only.is_empty() {
        let short = id.strip_prefix("standard:").unwrap_or(id);
        if !only.iter().any(|o| o == id || o == short) {
            return false;
        }
    }
    enabled(props, id)
}

/// Format a Kotlin source string with all enabled ktlint fixers.
pub fn fix_source(path: &str, src: &str, props: &Props, only: &[String]) -> FixResult {
    let script = path.ends_with(".kts");
    let mut cur = src.to_string();
    let mut total_edits = 0usize;
    let mut passes = 0u32;
    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut converged = false;

    for _ in 0..32 {
        let bytes = cur.as_bytes();
        let mut ws = KtWorkspace::default();
        if script {
            ws.parse_script(bytes);
        } else {
            ws.parse(bytes);
        }
        if ws.syntax_errors > 0 {
            break;
        }
        let f = KtFile::new(path, bytes, &ws.lexed, &ws.tree);
        if compiler_rejects(&f) {
            break;
        }
        let supp = Suppressions::of(&f, Some(props));
        let mut edits = Vec::new();

        if rule_active(props, only, "standard:no-trailing-spaces") {
            fix_no_trailing_spaces(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:final-newline") {
            fix_final_newline(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-consecutive-blank-lines") {
            fix_no_consecutive_blank_lines(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-empty-first-line-in-method-block") {
            fix_no_empty_first_line_in_method_block(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-empty-first-line-in-class-body") {
            fix_no_empty_first_line_in_class_body(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-blank-line-before-rbrace") {
            fix_no_blank_line_before_rbrace(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-semi") {
            fix_no_semi(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-empty-class-body") {
            fix_no_empty_class_body(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-unit-return") {
            fix_no_unit_return(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:modifier-order") {
            fix_modifier_order(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:import-ordering") {
            fix_import_ordering(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:colon-spacing") {
            fix_colon_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:comma-spacing") {
            fix_comma_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:curly-spacing") {
            fix_curly_spacing(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:paren-spacing") {
            fix_paren_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:square-brackets-spacing") {
            fix_square_brackets_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:dot-spacing") {
            fix_dot_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:range-spacing") {
            fix_range_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:double-colon-spacing") {
            fix_double_colon_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:op-spacing") {
            fix_op_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:unary-op-spacing") {
            fix_unary_op_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:keyword-spacing") {
            fix_keyword_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:comment-spacing") {
            fix_comment_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:fun-keyword-spacing") {
            fix_fun_keyword_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:spacing-between-function-name-and-opening-parenthesis") {
            fix_spacing_between_fun_name_and_lparen(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-start-of-body-spacing") {
            fix_function_start_of_body_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:nullable-type-spacing") {
            fix_nullable_type_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:spacing-around-angle-brackets") {
            fix_spacing_around_angle_brackets(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:try-catch-finally-spacing") {
            fix_try_catch_finally_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:unnecessary-parentheses-before-trailing-lambda") {
            fix_unnecessary_parens_before_trailing_lambda(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:string-template") {
            fix_string_template(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:trailing-comma-on-declaration-site") {
            fix_trailing_comma_decl(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:trailing-comma-on-call-site") {
            fix_trailing_comma_call(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-blank-line-in-list") {
            fix_no_blank_line_in_list(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-single-line-block-comment") {
            fix_no_single_line_block_comment(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-line-break-before-assignment") {
            fix_no_line_break_before_assignment(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-unused-imports") {
            fix_no_unused_imports(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-line-break-after-else") {
            fix_no_line_break_after_else(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:then-spacing") {
            fix_then_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:type-argument-list-spacing") {
            fix_type_argument_list_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:type-parameter-list-spacing") {
            fix_type_parameter_list_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:annotation-spacing") {
            fix_annotation_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:parameter-list-spacing") {
            fix_parameter_list_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-return-type-spacing") {
            super::fix_spacing::fix_function_return_type_spacing(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-type-modifier-spacing") {
            super::fix_spacing::fix_function_type_modifier_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-type-reference-spacing") {
            super::fix_spacing::fix_function_type_reference_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:modifier-list-spacing") {
            super::fix_spacing::fix_modifier_list_spacing(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-blank-lines-in-chained-method-calls") {
            super::fix_blank_lines::fix_no_blank_lines_in_chained_method_calls(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:blank-line-before-declaration") {
            super::fix_blank_lines::fix_blank_line_before_declaration(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:blank-line-between-when-conditions") {
            super::fix_blank_lines::fix_blank_line_between_when_conditions(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:spacing-between-declarations-with-annotations") {
            super::fix_blank_lines::fix_spacing_between_declarations_with_annotations(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:spacing-between-declarations-with-comments") {
            super::fix_blank_lines::fix_spacing_between_declarations_with_comments(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:block-comment-initial-star-alignment") {
            super::fix_comments::fix_block_comment_initial_star_alignment(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:comment-wrapping") {
            super::fix_comments::fix_comment_wrapping(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:kdoc-wrapping") {
            super::fix_comments::fix_kdoc_wrapping(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-expression-body") {
            super::fix_bracing::fix_function_expression_body(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:if-else-bracing") {
            super::fix_bracing::fix_if_else_bracing(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:multiline-if-else") {
            super::fix_bracing::fix_multiline_if_else(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:multiline-loop") {
            super::fix_bracing::fix_multiline_loop(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:when-entry-bracing") {
            super::fix_bracing::fix_when_entry_bracing(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:if-else-wrapping") {
            super::fix_bracing::fix_if_else_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:chain-wrapping") {
            super::fix_wrapping::fix_chain_wrapping(&f, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:enum-wrapping") {
            super::fix_wrapping::fix_enum_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:statement-wrapping") {
            super::fix_wrapping::fix_statement_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:annotation") {
            super::fix_wrapping::fix_annotation(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:string-template-indent") {
            super::fix_wrapping::fix_string_template_indent(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:property-wrapping") {
            super::fix_wrapping::fix_property_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:parameter-wrapping") {
            super::fix_wrapping::fix_parameter_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:context-receiver-wrapping") {
            super::fix_wrapping::fix_context_receiver_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:context-receiver-list-wrapping") {
            super::fix_wrapping::fix_context_receiver_list_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:binary-expression-wrapping") {
            super::fix_wrapping::fix_binary_expression_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:multiline-expression-wrapping") {
            super::fix_wrapping::fix_multiline_expression_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:expression-operand-wrapping") {
            super::fix_signatures::fix_expression_operand_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:argument-list-wrapping") {
            super::fix_signatures::fix_argument_list_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:parameter-list-wrapping") {
            super::fix_signatures::fix_parameter_list_wrapping(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:chain-method-continuation") {
            super::fix_signatures::fix_chain_method_continuation(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-signature") {
            super::fix_signatures::fix_function_signature(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:class-signature") {
            super::fix_signatures::fix_class_signature(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:function-literal") {
            super::fix_signatures::fix_function_literal(&f, props, &supp, &mut edits);
        }
        if rule_active(props, only, "standard:no-multi-spaces") {
            fix_no_multi_spaces(&f, &supp, &mut edits);
        }
        if edits.is_empty() && rule_active(props, only, "standard:wrapping") {
            super::fix_wrapping::fix_wrapping(&f, props, &supp, &mut edits);
        }
        if edits.is_empty() && rule_active(props, only, "standard:indent") {
            super::indent::fix_indent(&f, props, &supp, &mut edits);
        }

        match apply_edits(&cur, edits) {
            Some((next, n)) => {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                next.hash(&mut h);
                if !seen.insert(h.finish()) {
                    break;
                }
                cur = next;
                total_edits += n;
                passes += 1;
            }
            None => {
                converged = true;
                break;
            }
        }
    }

    // If the loop hit the pass cap or broke an oscillation before `standard:indent` got a clean
    // pass, run `fix_indent` once so indentation is not left broken across the file.
    if !converged && rule_active(props, only, "standard:indent") {
        let bytes = cur.as_bytes();
        let mut ws = KtWorkspace::default();
        if script {
            ws.parse_script(bytes);
        } else {
            ws.parse(bytes);
        }
        if ws.syntax_errors == 0 {
            let f = KtFile::new(path, bytes, &ws.lexed, &ws.tree);
            if !compiler_rejects(&f) {
                let supp = Suppressions::of(&f, Some(props));
                let mut edits = Vec::new();
                super::indent::fix_indent(&f, props, &supp, &mut edits);
                if let Some((next, n)) = apply_edits(&cur, edits) {
                    cur = next;
                    total_edits += n;
                    passes += 1;
                }
            }
        }
    }

    let changed = cur != src;
    FixResult { output: cur, changed, edits_applied: total_edits, passes }
}

// ---------------------------------------------------------------------------------------------
// Helpers

fn in_string_or_comment(f: &KtFile, offset: usize) -> bool {
    let off = offset as u32;
    if f.lexed.comments.iter().any(|c| c.start <= off && off < c.end) {
        return true;
    }
    for n in 0..f.tree.len() {
        if f.tree.k(n) == K::StringTemplate {
            let (s, e) = f.span(n);
            if s <= off && off < e {
                return true;
            }
        }
    }
    false
}

pub(super) fn has_comment_between(f: &KtFile, a: u32, b: u32) -> bool {
    f.lexed.comments.iter().any(|c| c.start >= a && c.end <= b)
}

fn same_line_gap<'a>(f: &'a KtFile, a: u32, b: u32) -> Option<&'a [u8]> {
    if a > b || has_comment_between(f, a, b) {
        return None;
    }
    let gap = &f.src[a as usize..b as usize];
    if gap.contains(&b'\n') || gap.contains(&b'\r') {
        return None;
    }
    Some(gap)
}

fn ensure_no_space_between(f: &KtFile, a: u32, b: u32, edits: &mut Vec<Edit>) {
    if let Some(gap) = same_line_gap(f, a, b) {
        if !gap.is_empty() && gap.iter().all(|&c| c == b' ' || c == b'\t') {
            edits.push(Edit { start: a as usize, end: b as usize, replacement: String::new() });
        }
    }
}

fn ensure_single_space_between(f: &KtFile, a: u32, b: u32, edits: &mut Vec<Edit>) {
    if let Some(gap) = same_line_gap(f, a, b) {
        if gap != b" " && gap.iter().all(|&c| c == b' ' || c == b'\t') {
            edits.push(Edit { start: a as usize, end: b as usize, replacement: " ".to_string() });
        }
    }
}

/// Mirror ktlint's `upsertWhitespaceBeforeMe`: replace any whitespace leaf immediately ending at
/// `offset` with `replacement`, or insert `replacement` at `offset` if none precedes it.
pub(super) fn upsert_ws_before(f: &KtFile, offset: u32, replacement: String, edits: &mut Vec<Edit>) {
    use super::util::{prev_leaf, Leaf};
    if let Some(leaf) = super::line_util::leaf_at(f, offset) {
        if let Some(Leaf::Ws(s, e)) = prev_leaf(f, leaf) {
            if e == offset {
                edits.push(Edit { start: s as usize, end: e as usize, replacement });
                return;
            }
        }
    }
    edits.push(Edit { start: offset as usize, end: offset as usize, replacement });
}

/// Mirror ktlint's `upsertWhitespaceAfterMe`: replace any whitespace leaf immediately starting at
/// `offset` with `replacement`, or insert `replacement` at `offset` if none follows it.
pub(super) fn upsert_ws_after(f: &KtFile, offset: u32, replacement: String, edits: &mut Vec<Edit>) {
    use super::util::Leaf;
    if let Some(Leaf::Ws(s, e)) = super::line_util::leaf_at(f, offset) {
        if s == offset {
            edits.push(Edit { start: s as usize, end: e as usize, replacement });
            return;
        }
    }
    edits.push(Edit { start: offset as usize, end: offset as usize, replacement });
}

// ---------------------------------------------------------------------------------------------
// Whitespace & Blank Lines

fn fix_no_trailing_spaces(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    let mut pos = 0usize;
    while pos < src.len() {
        let nl = src[pos..].iter().position(|&b| b == b'\n').map(|i| pos + i).unwrap_or(src.len());
        let line_end = if nl > pos && src[nl - 1] == b'\r' { nl - 1 } else { nl };
        let mut trim = line_end;
        while trim > pos && (src[trim - 1] == b' ' || src[trim - 1] == b'\t') {
            trim -= 1;
        }
        if trim < line_end && !in_string_or_comment(f, trim) && !supp.suppressed(trim as u32, "standard:no-trailing-spaces") {
            edits.push(Edit { start: trim, end: line_end, replacement: String::new() });
        }
        pos = if nl < src.len() { nl + 1 } else { src.len() };
    }
}

fn fix_final_newline(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    if src.is_empty() {
        return;
    }
    let want = EcView { props }.insert_final_newline();
    let has = src.ends_with(b"\n");
    if want && !has && !supp.suppressed(src.len().saturating_sub(1) as u32, "standard:final-newline") {
        edits.push(Edit { start: src.len(), end: src.len(), replacement: "\n".to_string() });
    } else if !want && has && !supp.suppressed(src.len().saturating_sub(1) as u32, "standard:final-newline") {
        let mut start = src.len() - 1;
        if start > 0 && src[start - 1] == b'\r' {
            start -= 1;
        }
        edits.push(Edit { start, end: src.len(), replacement: String::new() });
    }
}

fn fix_no_consecutive_blank_lines(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    let mut i = 0usize;
    while i < src.len() {
        if src[i] == b'\n' {
            let mut nls = 1usize;
            let mut j = i + 1;
            let mut last_nl = i;
            while j < src.len() {
                if src[j] == b' ' || src[j] == b'\t' || src[j] == b'\r' {
                    j += 1;
                } else if src[j] == b'\n' {
                    nls += 1;
                    last_nl = j;
                    j += 1;
                } else {
                    break;
                }
            }
            if nls >= 3 && !in_string_or_comment(f, i + 1) && !supp.suppressed((i + 1) as u32, "standard:no-consecutive-blank-lines") {
                edits.push(Edit { start: i, end: last_nl + 1, replacement: "\n\n".to_string() });
            }
            i = last_nl + 1;
        } else {
            i += 1;
        }
    }
}

fn remove_empty_first_line_after_lbrace(f: &KtFile, node: u32, rule_id: &str, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let ts = f.tree.tok_start[node as usize];
    let te = f.tree.tok_end[node as usize];
    if ts >= te || f.tok(ts).kind != T::LBrace {
        return;
    }
    let after = f.tok(ts).end as usize;
    let src = f.src;
    // Expect `\n` followed by at least one blank line (`\n`).
    let mut j = after;
    while j < src.len() && (src[j] == b' ' || src[j] == b'\t' || src[j] == b'\r') {
        j += 1;
    }
    if j >= src.len() || src[j] != b'\n' {
        return;
    }
    let first_nl = j;
    let mut k = first_nl + 1;
    let mut blank_end = None;
    while k < src.len() {
        if src[k] == b' ' || src[k] == b'\t' || src[k] == b'\r' {
            k += 1;
        } else if src[k] == b'\n' {
            blank_end = Some(k + 1);
            k += 1;
        } else {
            break;
        }
    }
    if let Some(end) = blank_end {
        if !has_comment_between(f, after as u32, end as u32) && !supp.suppressed((first_nl + 1) as u32, rule_id) {
            edits.push(Edit { start: first_nl + 1, end, replacement: String::new() });
        }
    }
}

fn remove_empty_first_line_after_tok(f: &KtFile, lbrace_end: usize, rule_id: &str, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    let mut j = lbrace_end;
    while j < src.len() && (src[j] == b' ' || src[j] == b'\t' || src[j] == b'\r') {
        j += 1;
    }
    if j >= src.len() || src[j] != b'\n' {
        return;
    }
    let first_nl = j;
    let mut k = first_nl + 1;
    let mut blank_end = None;
    while k < src.len() {
        if src[k] == b' ' || src[k] == b'\t' || src[k] == b'\r' {
            k += 1;
        } else if src[k] == b'\n' {
            blank_end = Some(k + 1);
            k += 1;
        } else {
            break;
        }
    }
    if let Some(end) = blank_end {
        if !has_comment_between(f, lbrace_end as u32, end as u32) && !supp.suppressed((first_nl + 1) as u32, rule_id) {
            edits.push(Edit { start: first_nl + 1, end, replacement: String::new() });
        }
    }
}

fn fix_no_empty_first_line_in_method_block(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{inside, owner, ws_after};
    for (ti, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::LBrace {
            continue;
        }
        let t = ti as u32;
        if ws_after(f, t).is_none() {
            continue;
        }
        if f.tree.k(owner(f, t)) == K::ClassBody || !inside(f, t, &[K::Fun]) {
            continue;
        }
        remove_empty_first_line_after_tok(f, tok.end as usize, "standard:no-empty-first-line-in-method-block", supp, edits);
    }
}

fn fix_no_empty_first_line_in_class_body(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    for n in 0..f.tree.len() {
        if f.tree.k(n) == K::ClassBody {
            remove_empty_first_line_after_lbrace(f, n, "standard:no-empty-first-line-in-class-body", supp, edits);
        }
    }
}

fn fix_no_blank_line_before_rbrace(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    for (ti, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::RBrace || ti == 0 {
            continue;
        }
        let prev_end = f.lexed.toks[ti - 1].end as usize;
        let rbrace_start = tok.start as usize;
        if prev_end >= rbrace_start || has_comment_between(f, prev_end as u32, rbrace_start as u32) {
            continue;
        }
        let gap = &src[prev_end..rbrace_start];
        let nl_count = gap.iter().filter(|&&b| b == b'\n').count();
        if nl_count >= 2 && !supp.suppressed(tok.start, "standard:no-blank-line-before-rbrace") {
            // Keep only the last newline + indentation before `}`.
            if let Some(last_nl_rel) = gap.iter().rposition(|&b| b == b'\n') {
                if let Some(first_nl_rel) = gap.iter().position(|&b| b == b'\n') {
                    edits.push(Edit {
                        start: prev_end + first_nl_rel,
                        end: prev_end + last_nl_rel,
                        replacement: String::new(),
                    });
                }
            }
        }
    }
}

fn fix_no_multi_spaces(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for i in 0..toks.len().saturating_sub(1) {
        let a = toks[i].end;
        let b = toks[i + 1].start;
        if let Some(gap) = same_line_gap(f, a, b) {
            if gap.len() >= 2 && gap.iter().all(|&c| c == b' ') && !supp.suppressed(a, "standard:no-multi-spaces") {
                edits.push(Edit { start: a as usize, end: b as usize, replacement: " ".to_string() });
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Declarations & Semicolons

fn fix_no_semi(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind != T::Semi {
            continue;
        }
        if supp.suppressed(tok.start, "standard:no-semi") {
            continue;
        }
        // Keep semicolons inside enum bodies (separating entries from members) or separating
        // two statements on the same line.
        let next = toks.get(i + 1);
        let at_eol = match next {
            None => true,
            Some(nt) => {
                nt.kind == T::Eof
                    || f.src[tok.end as usize..nt.start as usize].contains(&b'\n')
                    || nt.kind == T::RBrace
            }
        };
        if !at_eol {
            continue;
        }
        // Skip enum class bodies conservatively.
        let in_enum = (0..f.tree.len()).any(|n| {
            f.tree.k(n) == K::EnumEntry && {
                let p = f.tree.parent_of(n).unwrap_or(0);
                let (s, e) = f.span(p);
                s <= tok.start && tok.end <= e
            }
        });
        if in_enum {
            continue;
        }
        edits.push(Edit { start: tok.start as usize, end: tok.end as usize, replacement: String::new() });
    }
}

fn fix_no_empty_class_body(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{first_tok, last_tok, next_code, owner, text};
    use crate::rules::psi::psi_start;

    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::ClassBody {
            continue;
        }
        // Must have only `{` and `}` tokens and no comments inside.
        let Some(lb) = first_tok(f, n) else { continue };
        if f.tok(lb).kind != T::LBrace
            || next_code(f, lb).map(|t| f.tok(t).kind) != Some(T::RBrace)
            || last_tok(f, n) != Some(lb + 1)
        {
            continue;
        }
        let (s, e) = f.span(n);
        if has_comment_between(f, s, e) || supp.suppressed(s, "standard:no-empty-class-body") {
            continue;
        }
        // Anonymous object expressions (`object : Foo {}`) require their body.
        if tree.ancestor(n, &[K::ObjectLiteral]).is_some() {
            continue;
        }
        // ktlint keeps `companion object {}` unless a doc comment precedes the modifier list.
        if let Some(decl) = tree.parent_of(n) {
            let first = tree.tok_start[decl as usize];
            let comment_first = psi_start(f, decl) < f.tok(first).start;
            if !comment_first {
                if let Some(ml) = tree.child(decl, K::ModifierList) {
                    if first_tok(f, ml) == Some(first)
                        && (tree.tok_start[ml as usize]..tree.tok_end[ml as usize]).any(|t| {
                            owner(f, t) == ml
                                && f.tok(t).kind == T::Ident
                                && text(f, f.tok(t).start, f.tok(t).end) == b"companion"
                        })
                    {
                        continue;
                    }
                }
            }
        }
        // Also remove leading horizontal space before `{`.
        let mut start = s as usize;
        while start > 0 && (f.src[start - 1] == b' ' || f.src[start - 1] == b'\t') {
            start -= 1;
        }
        edits.push(Edit { start, end: e as usize, replacement: String::new() });
    }
}

fn fix_no_unit_return(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Fun {
            continue;
        }
        // Only block-body functions (`fun foo(): Unit { ... }`), not expression bodies.
        if tree.child(n, K::Block).is_none() {
            continue;
        }
        let Some(tr) = tree.child(n, K::TypeReference) else { continue };
        if f.text(tr) != b"Unit" {
            continue;
        }
        let (tr_s, tr_e) = f.span(tr);
        if supp.suppressed(tr_s, "standard:no-unit-return") {
            continue;
        }
        // Find the `:` token right before `tr`.
        let mut colon_start = None;
        for t in tree.tok_start[n as usize]..tree.tok_end[n as usize] {
            let tok = f.tok(t);
            if tok.kind == T::Colon && tok.end <= tr_s {
                colon_start = Some(tok.start as usize);
            }
        }
        let Some(mut start) = colon_start else { continue };
        while start > 0 && (f.src[start - 1] == b' ' || f.src[start - 1] == b'\t') {
            start -= 1;
        }
        edits.push(Edit { start, end: tr_e as usize, replacement: String::new() });
    }
}

const MODIFIER_ORDER: &[&str] = &[
    "public", "protected", "private", "internal",
    "expect", "actual",
    "final", "open", "abstract", "sealed", "const",
    "external",
    "override",
    "lateinit",
    "tailrec",
    "vararg",
    "suspend",
    "inner",
    "enum", "annotation", "fun",
    "companion",
    "inline", "value",
    "infix",
    "operator",
    "data",
];

fn modifier_rank(s: &str) -> Option<usize> {
    MODIFIER_ORDER.iter().position(|&m| m == s)
}

fn fix_modifier_order(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::ModifierList {
            continue;
        }
        // Collect modifier keyword tokens directly in this ModifierList (skipping annotations).
        let mut mods: Vec<(u32, u32, usize, &str)> = Vec::new();
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        let mut has_ann_between = false;
        for t in ts..te {
            let tok = f.tok(t);
            // Skip tokens inside AnnotationEntry / Annotation children.
            let inside_ann = tree.children(n).any(|c| {
                matches!(tree.k(c), K::AnnotationEntry | K::Annotation)
                    && tree.tok_start[c as usize] <= t
                    && t < tree.tok_end[c as usize]
            });
            if inside_ann {
                if !mods.is_empty() {
                    has_ann_between = true;
                }
                continue;
            }
            let text = std::str::from_utf8(&f.src[tok.start as usize..tok.end as usize]).unwrap_or("");
            if let Some(rank) = modifier_rank(text) {
                mods.push((tok.start, tok.end, rank, text));
            }
        }
        if has_ann_between || mods.len() < 2 {
            continue;
        }
        if mods.windows(2).all(|w| w[0].2 <= w[1].2) {
            continue;
        }
        let span_start = mods.first().unwrap().0;
        let span_end = mods.last().unwrap().1;
        if has_comment_between(f, span_start, span_end)
            || f.src[span_start as usize..span_end as usize].contains(&b'\n')
            || supp.suppressed(span_start, "standard:modifier-order")
        {
            continue;
        }
        let mut sorted = mods.clone();
        sorted.sort_by_key(|m| m.2);
        let replacement = sorted.iter().map(|m| m.3).collect::<Vec<_>>().join(" ");
        edits.push(Edit { start: span_start as usize, end: span_end as usize, replacement });
    }
}

fn fix_import_ordering(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let Some(list) = tree.child(0, K::ImportList) else { return };
    let imports: Vec<u32> = tree.children(list).filter(|&c| tree.k(c) == K::ImportDirective).collect();
    if imports.len() < 2 {
        return;
    }
    let (start, end) = f.span(list);
    if has_comment_between(f, start, end) || supp.suppressed(start, "standard:import-ordering") {
        return;
    }
    let lines: Vec<&str> = imports.iter().map(|&n| f.text_str(n).trim()).collect();
    let mut sorted = lines.clone();
    sorted.sort();
    sorted.dedup();
    let replacement = sorted.join("\n");
    if replacement != f.text_str(list).trim() {
        edits.push(Edit { start: start as usize, end: end as usize, replacement });
    }
}

// ---------------------------------------------------------------------------------------------
// Spacing Rules

fn fix_colon_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind != T::Colon || i == 0 || i + 1 >= toks.len() {
            continue;
        }
        if supp.suppressed(tok.start, "standard:colon-spacing") {
            continue;
        }
        let prev = toks[i - 1];
        let next = toks[i + 1];
        // Skip annotation use-site targets (`@file:`, `@get:`) and `::`.
        if prev.kind == T::Colon || next.kind == T::Colon {
            continue;
        }
        let in_ann_target = (0..f.tree.len()).any(|n| {
            matches!(f.tree.k(n), K::AnnotationEntry | K::Annotation) && {
                let (s, e) = f.span(n);
                s <= tok.start && tok.end <= e
            }
        });
        if in_ann_target {
            continue;
        }
        // Supertype lists, type constraints, type parameter bounds, and constructor delegation have a space before `:`.
        let spacing_before = {
            let o = super::util::owner(f, i as u32);
            let pk = f.tree.k(o);
            let gk = f.tree.parent_of(o).map(|p| f.tree.k(p));
            matches!(pk, K::Class | K::ObjectDeclaration | K::SecondaryConstructor | K::TypeConstraint)
                || gk == Some(K::TypeParameterList)
        };
        if spacing_before {
            ensure_single_space_between(f, prev.end, tok.start, edits);
        } else {
            ensure_no_space_between(f, prev.end, tok.start, edits);
        }
        ensure_single_space_between(f, tok.end, next.start, edits);
    }
}

fn fix_comma_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind != T::Comma || i == 0 || i + 1 >= toks.len() {
            continue;
        }
        if supp.suppressed(tok.start, "standard:comma-spacing") {
            continue;
        }
        ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
        if !matches!(toks[i + 1].kind, T::RPar | T::RBracket | T::RBrace | T::Gt) {
            ensure_single_space_between(f, tok.end, toks[i + 1].start, edits);
        }
    }
}

fn fix_curly_spacing(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{inside, owner, prev_leaf, prev_leaf_of_tok, Leaf};

    if (EcView { props }).indent_size() <= 0 {
        return;
    }
    let tok_kind = |l: Option<Leaf>| match l {
        Some(Leaf::Tok(t)) => Some(f.tok(t).kind),
        _ => None,
    };
    let is_ws = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws());
    let ws_same_line = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws() && !l.is_ws_with_newline(f));

    for (i, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::LBrace || i == 0 {
            continue;
        }
        let t = i as u32;
        if inside(f, t, &[K::StringTemplate]) || supp.suppressed(tok.start, "standard:curly-spacing") {
            continue;
        }
        let prev = prev_leaf_of_tok(f, t);
        let o = owner(f, t);
        let in_lambda =
            f.tree.k(o) == K::FunctionLiteral && f.tree.parent_of(o).is_some_and(|p| f.tree.k(p) == K::Lambda);
        let pk = tok_kind(prev);
        if ws_same_line(prev) && matches!(tok_kind(prev_leaf(f, prev.unwrap())), Some(T::LPar | T::At)) {
            if let Some(Leaf::Ws(s, e)) = prev {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            }
            continue;
        }
        let before = is_ws(prev) || pk == Some(T::At) || (matches!(pk, Some(T::LPar | T::LBracket)) && in_lambda);
        if !before {
            edits.push(Edit { start: tok.start as usize, end: tok.start as usize, replacement: " ".to_string() });
        }
    }
}

fn fix_paren_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind == T::LPar && i + 1 < toks.len() && !supp.suppressed(tok.start, "standard:paren-spacing") {
            ensure_no_space_between(f, tok.end, toks[i + 1].start, edits);
        } else if tok.kind == T::RPar && i > 0 && !supp.suppressed(tok.start, "standard:paren-spacing") {
            ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
        }
    }
}

fn fix_square_brackets_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind == T::LBracket && i + 1 < toks.len() && !supp.suppressed(tok.start, "standard:square-brackets-spacing") {
            ensure_no_space_between(f, tok.end, toks[i + 1].start, edits);
        } else if tok.kind == T::RBracket && i > 0 && !supp.suppressed(tok.start, "standard:square-brackets-spacing") {
            ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
        }
    }
}

fn fix_dot_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{next_leaf_of_tok, prev_leaf_of_tok, Leaf};

    for (i, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::Dot {
            continue;
        }
        if supp.suppressed(tok.start, "standard:dot-spacing") {
            continue;
        }
        let t = i as u32;
        if let Some(l @ Leaf::Ws(s, e)) = prev_leaf_of_tok(f, t) {
            if !l.is_ws_with_newline(f) {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            }
        }
        if let Some(Leaf::Ws(s, e)) = next_leaf_of_tok(f, t) {
            edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
        }
    }
}

fn fix_range_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if matches!(tok.kind, T::Range | T::RangeUntil) && i > 0 && i + 1 < toks.len() {
            if supp.suppressed(tok.start, "standard:range-spacing") {
                continue;
            }
            ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
            ensure_no_space_between(f, tok.end, toks[i + 1].start, edits);
        }
    }
}

fn fix_double_colon_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{first_tok, inside, next_leaf_of_tok, owner, prev_leaf_of_tok, Leaf};

    for (i, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::ColonColon {
            continue;
        }
        if supp.suppressed(tok.start, "standard:double-colon-spacing") {
            continue;
        }
        let t = i as u32;
        if let Some(p @ Leaf::Ws(s, e)) = prev_leaf_of_tok(f, t) {
            let same_line = !p.is_ws_with_newline(f);
            if inside(f, t, &[K::ClassLiteral]) {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            } else if inside(f, t, &[K::CallableRef]) {
                let o = owner(f, t);
                let first = f.tree.k(o) == K::CallableRef && first_tok(f, o) == Some(t);
                if first {
                    if same_line && e - s > 1 {
                        edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
                    }
                } else if same_line {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                }
            }
        }
        if let Some(Leaf::Ws(s, e)) = next_leaf_of_tok(f, t) {
            edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
        }
    }
}

fn fix_op_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Binary {
            continue;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { continue };
        let op_t = tree.tok_start[op as usize];
        let kind = f.tok(op_t).kind;
        if !matches!(
            kind,
            T::Plus | T::Minus | T::Mul | T::Div | T::Perc
                | T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq
                | T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq
                | T::Lt | T::Gt | T::LtEq | T::GtEq
                | T::AndAnd | T::OrOr | T::Elvis
        ) {
            continue;
        }
        let (op_s, op_e) = f.span(op);
        if supp.suppressed(op_s, "standard:op-spacing") {
            continue;
        }
        if op_t > 0 {
            ensure_single_space_between(f, f.tok(op_t - 1).end, op_s, edits);
        }
        if (op_t as usize) + 1 < f.lexed.toks.len() {
            ensure_single_space_between(f, op_e, f.tok(op_t + 1).start, edits);
        }
    }
}

fn fix_unary_op_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Prefix {
            continue;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { continue };
        let op_t = tree.tok_start[op as usize];
        if !matches!(f.tok(op_t).kind, T::Excl | T::PlusPlus | T::MinusMinus | T::Plus | T::Minus) {
            continue;
        }
        let (op_s, op_e) = f.span(op);
        if supp.suppressed(op_s, "standard:unary-op-spacing") {
            continue;
        }
        if (op_t as usize) + 1 < f.lexed.toks.len() {
            ensure_no_space_between(f, op_e, f.tok(op_t + 1).start, edits);
        }
    }
}

fn fix_keyword_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if !matches!(tok.kind, T::If | T::For | T::While | T::When | T::Try | T::Else | T::Do) {
            continue;
        }
        if i + 1 >= toks.len() || supp.suppressed(tok.start, "standard:keyword-spacing") {
            continue;
        }
        let next = toks[i + 1];
        if matches!(next.kind, T::LPar | T::LBrace) {
            ensure_single_space_between(f, tok.end, next.start, edits);
        }
    }
}

fn fix_comment_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    for cm in &f.lexed.comments {
        if cm.kind != CommentKind::Line {
            continue;
        }
        if supp.suppressed(cm.start, "standard:comment-spacing") {
            continue;
        }
        let raw = &f.src[cm.start as usize..cm.end as usize];
        let Some(rest) = raw.strip_prefix(b"//") else { continue };
        if rest.is_empty() || matches!(rest[0], b' ' | b'\t' | b'/' | b'!' | b'#') {
            continue;
        }
        // Keep `//noinspection` and `//region`/`//endregion`.
        if rest.starts_with(b"noinspection") || rest.starts_with(b"region") || rest.starts_with(b"endregion") {
            continue;
        }
        edits.push(Edit {
            start: (cm.start + 2) as usize,
            end: (cm.start + 2) as usize,
            replacement: " ".to_string(),
        });
    }
}

fn fix_fun_keyword_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::util::{next_leaf_of_tok, Leaf};

    for (i, tok) in f.lexed.toks.iter().enumerate() {
        if tok.kind != T::Fun {
            continue;
        }
        if supp.suppressed(tok.start, "standard:fun-keyword-spacing") {
            continue;
        }
        match next_leaf_of_tok(f, i as u32) {
            Some(l @ Leaf::Ws(s, e)) if l.text(f) != b" " => {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
            }
            Some(Leaf::Tok(n)) if f.tok(n).kind == T::Ident => {
                let at = f.tok(n).start as usize;
                edits.push(Edit { start: at, end: at, replacement: " ".to_string() });
            }
            _ => {}
        }
    }
}

fn fix_spacing_between_fun_name_and_lparen(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Fun {
            continue;
        }
        let Some(name) = tree.child(n, K::Name) else { continue };
        let Some(params) = tree.child(n, K::ValueParameterList) else { continue };
        let name_end = f.span(name).1;
        let params_start = f.span(params).0;
        if name_end < params_start
            && !supp.suppressed(name_end, "standard:spacing-between-function-name-and-opening-parenthesis")
        {
            ensure_no_space_between(f, name_end, params_start, edits);
        }
    }
}

fn fix_function_start_of_body_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Fun {
            continue;
        }
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        for t in ts..te {
            let tok = f.tok(t);
            if tok.kind == T::Eq {
                // Only the top-level `=` of an expression-body function (not inside default params).
                let in_params = tree
                    .child(n, K::ValueParameterList)
                    .is_some_and(|p| tree.tok_start[p as usize] <= t && t < tree.tok_end[p as usize]);
                let in_block = tree
                    .child(n, K::Block)
                    .is_some_and(|b| tree.tok_start[b as usize] <= t && t < tree.tok_end[b as usize]);
                if in_params || in_block {
                    continue;
                }
                if supp.suppressed(tok.start, "standard:function-start-of-body-spacing") {
                    break;
                }
                if t > 0 {
                    ensure_single_space_between(f, f.tok(t - 1).end, tok.start, edits);
                }
                if (t as usize) + 1 < f.lexed.toks.len() {
                    ensure_single_space_between(f, tok.end, f.tok(t + 1).start, edits);
                }
                break;
            }
        }
    }
}

fn fix_nullable_type_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::NullableType {
            continue;
        }
        let te = tree.tok_end[n as usize];
        if te >= 2 && f.tok(te - 1).kind == T::Quest {
            let q = f.tok(te - 1);
            if !supp.suppressed(q.start, "standard:nullable-type-spacing") {
                ensure_no_space_between(f, f.tok(te - 2).end, q.start, edits);
            }
        }
    }
}

fn fix_spacing_around_angle_brackets(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if !matches!(tree.k(n), K::TypeArgumentList | K::TypeParameterList) {
            continue;
        }
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        if te < ts + 2 {
            continue;
        }
        let lt = f.tok(ts);
        let gt = f.tok(te - 1);
        if lt.kind == T::Lt && !supp.suppressed(lt.start, "standard:spacing-around-angle-brackets") {
            ensure_no_space_between(f, lt.end, f.tok(ts + 1).start, edits);
        }
        if gt.kind == T::Gt && !supp.suppressed(gt.start, "standard:spacing-around-angle-brackets") {
            ensure_no_space_between(f, f.tok(te - 2).end, gt.start, edits);
        }
    }
}

fn fix_try_catch_finally_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if !matches!(tree.k(n), K::Catch | K::Finally) {
            continue;
        }
        let ts = tree.tok_start[n as usize];
        let tok = f.tok(ts);
        if supp.suppressed(tok.start, "standard:try-catch-finally-spacing") {
            continue;
        }
        if ts > 0 && f.tok(ts - 1).kind == T::RBrace {
            ensure_single_space_between(f, f.tok(ts - 1).end, tok.start, edits);
        }
        if (ts as usize) + 1 < f.lexed.toks.len() && matches!(f.tok(ts + 1).kind, T::LPar | T::LBrace) {
            ensure_single_space_between(f, tok.end, f.tok(ts + 1).start, edits);
        }
    }
}

fn fix_unnecessary_parens_before_trailing_lambda(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Call {
            continue;
        }
        let Some(args) = tree.child(n, K::ValueArgumentList) else { continue };
        if tree.child(n, K::LambdaArgument).is_none() {
            continue;
        }
        // Only empty `()` (exactly 2 tokens: `(` and `)`).
        let ts = tree.tok_start[args as usize];
        let te = tree.tok_end[args as usize];
        if te != ts + 2 || f.tok(ts).kind != T::LPar || f.tok(ts + 1).kind != T::RPar {
            continue;
        }
        let (s, e) = f.span(args);
        if has_comment_between(f, s, e)
            || supp.suppressed(s, "standard:unnecessary-parentheses-before-trailing-lambda")
        {
            continue;
        }
        edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
    }
}

fn fix_string_template(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::LongTemplateEntry {
            continue;
        }
        let (s, e) = f.span(n);
        if supp.suppressed(s, "standard:string-template") {
            continue;
        }
        let text = f.text_str(n);
        let Some(inner) = text.strip_prefix("${").and_then(|t| t.strip_suffix('}')) else {
            continue;
        };
        if inner.is_empty() || !super::string_template::is_part_of_identifier(inner) {
            continue;
        }
        // Only plain identifiers or `this` (excludes keywords/literals like `null`, `true`, `false`).
        let Some(expr) = tree.first_child(n) else { continue };
        if !matches!(tree.k(expr), K::NameRef | K::This) {
            continue;
        }
        // Match ktlint's StringTemplateRule: when another template entry follows, it must be a
        // literal entry (not an escape sequence such as `\n`) that cannot continue the identifier.
        let Some(parent) = tree.parent_of(n) else { continue };
        let next = tree.end[n as usize];
        let closes = if next < tree.end[parent as usize] {
            if tree.k(next) != K::LiteralStringEntry {
                continue;
            }
            let t = f.text_str(next);
            let Some(c) = t.chars().next() else { continue };
            (c as u32) > 0xFFFF || !super::string_template::is_part_of_identifier(&t[..c.len_utf8()])
        } else {
            true
        };
        if !closes {
            continue;
        }
        edits.push(Edit {
            start: s as usize,
            end: e as usize,
            replacement: format!("${inner}"),
        });
    }
}

fn fix_trailing_comma_in_list(
    f: &KtFile,
    list_kind: K,
    item_kind: K,
    allow: bool,
    rule_id: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != list_kind {
            continue;
        }
        // Lambda parameter lists are owned by `FunctionLiteral` (no enclosing `(...)`; a
        // destructuring parameter's own `(...)` would otherwise be mistaken for the list parens).
        if list_kind == K::ValueParameterList
            && tree.parent_of(n).is_some_and(|p| tree.k(p) == K::FunctionLiteral)
        {
            continue;
        }
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        if te < ts + 3
            || f.tok(ts).kind != T::LPar
            || f.tok(te - 1).kind != T::RPar
            || super::tree_util::last_own(f, n, T::RPar) != Some(te - 1)
        {
            continue;
        }
        let Some(last_item) = tree.children(n).filter(|&c| tree.k(c) == item_kind).last() else {
            continue;
        };
        let last_end = f.span(last_item).1;
        let rpar_start = f.tok(te - 1).start;
        if last_end > rpar_start {
            continue;
        }
        let trailing_comma = (tree.tok_end[last_item as usize]..te - 1).find(|&t| f.tok(t).kind == T::Comma);
        let multiline = f.src[last_end as usize..rpar_start as usize].contains(&b'\n');
        if !allow || !multiline {
            if let Some(ct) = trailing_comma {
                let ct_tok = f.tok(ct);
                if !supp.suppressed(ct_tok.start, rule_id) {
                    edits.push(Edit {
                        start: ct_tok.start as usize,
                        end: ct_tok.end as usize,
                        replacement: String::new(),
                    });
                }
            }
            continue;
        }
        if trailing_comma.is_some() || supp.suppressed(last_end, rule_id) {
            continue;
        }
        edits.push(Edit {
            start: last_end as usize,
            end: last_end as usize,
            replacement: ",".to_string(),
        });
    }
}

fn fix_trailing_comma_decl(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let ec = EcView { props };
    let allow = ec.bool("ij_kotlin_allow_trailing_comma", true);
    fix_trailing_comma_in_list(
        f,
        K::ValueParameterList,
        K::ValueParameter,
        allow,
        "standard:trailing-comma-on-declaration-site",
        supp,
        edits,
    );
}

fn fix_trailing_comma_call(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let ec = EcView { props };
    let allow = ec.bool("ij_kotlin_allow_trailing_comma_on_call_site", true);
    fix_trailing_comma_in_list(
        f,
        K::ValueArgumentList,
        K::ValueArgument,
        allow,
        "standard:trailing-comma-on-call-site",
        supp,
        edits,
    );
}

fn fix_no_blank_line_in_list(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if !matches!(tree.k(n), K::ValueParameterList | K::ValueArgumentList) {
            continue;
        }
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        for t in ts..te.saturating_sub(1) {
            let a = f.tok(t).end as usize;
            let b = f.tok(t + 1).start as usize;
            if a >= b || has_comment_between(f, a as u32, b as u32) {
                continue;
            }
            let gap = &f.src[a..b];
            let nls = gap.iter().filter(|&&c| c == b'\n').count();
            if nls >= 2 && !supp.suppressed(a as u32, "standard:no-blank-line-in-list") {
                if let (Some(first_nl), Some(last_nl)) =
                    (gap.iter().position(|&c| c == b'\n'), gap.iter().rposition(|&c| c == b'\n'))
                {
                    edits.push(Edit {
                        start: a + first_nl,
                        end: a + last_nl,
                        replacement: String::new(),
                    });
                }
            }
        }
    }
}

fn fix_no_single_line_block_comment(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    for cm in &f.lexed.comments {
        if cm.kind != CommentKind::Block {
            continue;
        }
        if supp.suppressed(cm.start, "standard:no-single-line-block-comment") {
            continue;
        }
        let raw = &src[cm.start as usize..cm.end as usize];
        if raw.contains(&b'\n') || raw.starts_with(b"/**") {
            continue;
        }
        let Some(inner) = raw.strip_prefix(b"/*").and_then(|b| b.strip_suffix(b"*/")) else {
            continue;
        };
        // Only standalone block comments (nothing but whitespace before/after on the same line).
        let line_start = src[..cm.start as usize].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let line_end = src[cm.end as usize..].iter().position(|&b| b == b'\n').map_or(src.len(), |i| cm.end as usize + i);
        if !src[line_start..cm.start as usize].iter().all(|&b| b == b' ' || b == b'\t') {
            continue;
        }
        if !src[cm.end as usize..line_end].iter().all(|&b| b == b' ' || b == b'\t' || b == b'\r') {
            continue;
        }
        let Ok(text) = std::str::from_utf8(inner) else { continue };
        let trimmed = text.trim();
        let replacement = if trimmed.is_empty() { "//".to_string() } else { format!("// {trimmed}") };
        edits.push(Edit { start: cm.start as usize, end: cm.end as usize, replacement });
    }
}

fn fix_no_line_break_before_assignment(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind != T::Eq || i == 0 || i + 1 >= toks.len() {
            continue;
        }
        if supp.suppressed(tok.start, "standard:no-line-break-before-assignment") {
            continue;
        }
        let prev_end = toks[i - 1].end as usize;
        let eq_start = tok.start as usize;
        let next_start = toks[i + 1].start as usize;
        if has_comment_between(f, prev_end as u32, next_start as u32) {
            continue;
        }
        let before = &f.src[prev_end..eq_start];
        if before.contains(&b'\n') {
            // Move `=` to the end of the previous line, preserving the newline + indentation before RHS.
            let Ok(before_str) = std::str::from_utf8(before) else { continue };
            edits.push(Edit {
                start: prev_end,
                end: next_start,
                replacement: format!(" ={before_str}"),
            });
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Step 4 fixers

fn fix_no_unused_imports(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let src = f.src;
    let mut nodes = super::no_unused_imports::unused_import_nodes(f);
    nodes.sort_unstable();
    nodes.dedup();
    for node in nodes {
        let (s, e) = f.span(node);
        if supp.suppressed(s, "standard:no-unused-imports") {
            continue;
        }
        let mut start = s as usize;
        let mut end = e as usize;
        // Include leading horizontal whitespace on the same line.
        while start > 0 && (src[start - 1] == b' ' || src[start - 1] == b'\t') {
            start -= 1;
        }
        // Include trailing horizontal whitespace and newline if present.
        while end < src.len() && (src[end] == b' ' || src[end] == b'\t' || src[end] == b'\r') {
            end += 1;
        }
        if end < src.len() && src[end] == b'\n' {
            end += 1;
        } else if start > 0 && src[start - 1] == b'\n' {
            start -= 1;
        }
        edits.push(Edit { start, end, replacement: String::new() });
    }
}

fn fix_no_line_break_after_else(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind != T::Else || i + 1 >= toks.len() {
            continue;
        }
        let next = &toks[i + 1];
        if !matches!(next.kind, T::If | T::LBrace) {
            continue;
        }
        if has_comment_between(f, tok.end, next.start) {
            continue;
        }
        let gap = &f.src[tok.end as usize..next.start as usize];
        if !gap.contains(&b'\n') {
            continue;
        }
        if supp.suppressed(tok.end + 1, "standard:no-line-break-after-else") {
            continue;
        }
        edits.push(Edit {
            start: tok.end as usize,
            end: next.start as usize,
            replacement: " ".to_string(),
        });
    }
}

fn fix_then_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let toks = &f.lexed.toks;
    for n in 0..tree.len() {
        if tree.k(n) != K::Then {
            continue;
        }
        let ts = tree.tok_start[n as usize] as usize;
        let te = tree.tok_end[n as usize] as usize;
        if ts >= te || te > toks.len() {
            continue;
        }
        let first_start = toks[ts].start as usize;
        let last_end = toks[te - 1].end as usize;
        if ts > 0 && toks[ts - 1].end as usize == first_start && !supp.suppressed(first_start as u32, "standard:then-spacing") {
            edits.push(Edit { start: first_start, end: first_start, replacement: " ".to_string() });
        }
        if let Some(parent) = tree.parent_of(n) {
            if (te as u32) < tree.tok_end[parent as usize]
                && te < toks.len()
                && toks[te].start as usize == last_end
                && !supp.suppressed(last_end as u32, "standard:then-spacing")
            {
                edits.push(Edit { start: last_end, end: last_end, replacement: " ".to_string() });
            }
        }
    }
}

fn fix_type_argument_list_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let toks = &f.lexed.toks;
    for n in 0..tree.len() {
        if tree.k(n) != K::TypeArgumentList {
            continue;
        }
        let ts = tree.tok_start[n as usize] as usize;
        let te = tree.tok_end[n as usize] as usize;
        if ts + 1 >= te || te > toks.len() {
            continue;
        }
        let lt = ts;
        let gt = te - 1;
        if toks[lt].kind != T::Lt || toks[gt].kind != T::Gt {
            continue;
        }
        // Remove whitespace before `<`.
        if lt > 0 && toks[lt - 1].end < toks[lt].start && !has_comment_between(f, toks[lt - 1].end, toks[lt].start) {
            if !supp.suppressed(toks[lt - 1].end, "standard:type-argument-list-spacing") {
                edits.push(Edit { start: toks[lt - 1].end as usize, end: toks[lt].start as usize, replacement: String::new() });
            }
        }
        // Remove whitespace after `>` when not in TypeReference and not followed by trailing lambda.
        let in_type = tree.ancestor(n, &[K::TypeReference]).is_some();
        let lambda = tree.ancestor(n, &[K::Call]).is_some_and(|c| tree.child(c, K::LambdaArgument).is_some());
        if !in_type && !lambda && gt + 1 < toks.len() && toks[gt].end < toks[gt + 1].start && !has_comment_between(f, toks[gt].end, toks[gt + 1].start) {
            if !supp.suppressed(toks[gt].end, "standard:type-argument-list-spacing") {
                edits.push(Edit { start: toks[gt].end as usize, end: toks[gt + 1].start as usize, replacement: String::new() });
            }
        }
        // Inside `<...>` on a single line.
        if !f.text(n).contains(&b'\n') {
            if lt + 1 < gt && toks[lt].end < toks[lt + 1].start && !has_comment_between(f, toks[lt].end, toks[lt + 1].start) {
                if !supp.suppressed(toks[lt].end, "standard:type-argument-list-spacing") {
                    edits.push(Edit { start: toks[lt].end as usize, end: toks[lt + 1].start as usize, replacement: String::new() });
                }
            }
            if gt > lt + 1 && toks[gt - 1].end < toks[gt].start && !has_comment_between(f, toks[gt - 1].end, toks[gt].start) {
                if !supp.suppressed(toks[gt - 1].end, "standard:type-argument-list-spacing") {
                    edits.push(Edit { start: toks[gt - 1].end as usize, end: toks[gt].start as usize, replacement: String::new() });
                }
            }
        }
    }
}

fn fix_type_parameter_list_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let toks = &f.lexed.toks;
    for n in 0..tree.len() {
        if tree.k(n) != K::TypeParameterList {
            continue;
        }
        let ts = tree.tok_start[n as usize] as usize;
        let te = tree.tok_end[n as usize] as usize;
        if ts + 1 >= te || te > toks.len() {
            continue;
        }
        let lt = ts;
        let gt = te - 1;
        if toks[lt].kind != T::Lt || toks[gt].kind != T::Gt {
            continue;
        }
        let parent = tree.parent_of(n).unwrap_or(0);
        let pk = tree.k(parent);
        match pk {
            K::Class | K::TypeAlias => {
                if lt > 0
                    && (lt as u32) > tree.tok_start[parent as usize]
                    && toks[lt - 1].end < toks[lt].start
                    && !has_comment_between(f, toks[lt - 1].end, toks[lt].start)
                    && !supp.suppressed(toks[lt - 1].end, "standard:type-parameter-list-spacing")
                {
                    edits.push(Edit { start: toks[lt - 1].end as usize, end: toks[lt].start as usize, replacement: String::new() });
                }
            }
            K::Fun => {
                if lt > 0 && !has_comment_between(f, toks[lt - 1].end, toks[lt].start) {
                    let gap = &f.src[toks[lt - 1].end as usize..toks[lt].start as usize];
                    if gap != b" " && !supp.suppressed(toks[lt - 1].end, "standard:type-parameter-list-spacing") {
                        edits.push(Edit { start: toks[lt - 1].end as usize, end: toks[lt].start as usize, replacement: " ".to_string() });
                    }
                }
                if gt + 1 < toks.len() && !has_comment_between(f, toks[gt].end, toks[gt + 1].start) {
                    let gap = &f.src[toks[gt].end as usize..toks[gt + 1].start as usize];
                    if gap != b" " && !supp.suppressed(toks[gt].end, "standard:type-parameter-list-spacing") {
                        edits.push(Edit { start: toks[gt].end as usize, end: toks[gt + 1].start as usize, replacement: " ".to_string() });
                    }
                }
            }
            _ => {}
        }
        // Inside `<...>` on a single line.
        if !f.text(n).contains(&b'\n') {
            if lt + 1 < gt && toks[lt].end < toks[lt + 1].start && !has_comment_between(f, toks[lt].end, toks[lt + 1].start) {
                if !supp.suppressed(toks[lt].end, "standard:type-parameter-list-spacing") {
                    edits.push(Edit { start: toks[lt].end as usize, end: toks[lt + 1].start as usize, replacement: String::new() });
                }
            }
            if gt > lt + 1 && toks[gt - 1].end < toks[gt].start && !has_comment_between(f, toks[gt - 1].end, toks[gt].start) {
                if !supp.suppressed(toks[gt - 1].end, "standard:type-parameter-list-spacing") {
                    edits.push(Edit { start: toks[gt - 1].end as usize, end: toks[gt].start as usize, replacement: String::new() });
                }
            }
        }
    }
}

fn fix_annotation_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let toks = &f.lexed.toks;
    for n in 0..tree.len() {
        if tree.k(n) != K::ModifierList {
            continue;
        }
        let anns: Vec<u32> = tree.children(n).filter(|&c| tree.k(c) == K::AnnotationEntry).collect();
        if anns.is_empty() {
            continue;
        }
        if supp.suppressed(f.span(n).1, "standard:annotation-spacing") {
            continue;
        }
        // Collapse blank lines after each annotation entry and after the modifier list itself.
        let mut check_after = anns;
        check_after.push(n);
        for item in check_after {
            let te = tree.tok_end[item as usize] as usize;
            if te == 0 || te >= toks.len() {
                continue;
            }
            let s = toks[te - 1].end as usize;
            let e = toks[te].start as usize;
            if s >= e || has_comment_between(f, s as u32, e as u32) {
                continue;
            }
            let gap = &f.src[s..e];
            if gap.iter().filter(|&&b| b == b'\n').count() > 1 {
                let last_nl = gap.iter().rposition(|&b| b == b'\n').unwrap();
                let Ok(indent) = std::str::from_utf8(&gap[last_nl + 1..]) else { continue };
                edits.push(Edit { start: s, end: e, replacement: format!("\n{indent}") });
            }
        }
    }
}

fn fix_parameter_list_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let tree = f.tree;
    let toks = &f.lexed.toks;
    for n in 0..tree.len() {
        if tree.k(n) != K::ValueParameterList {
            continue;
        }
        let ts = tree.tok_start[n as usize] as usize;
        let te = tree.tok_end[n as usize] as usize;
        if ts + 1 >= te || te > toks.len() {
            continue;
        }
        let lp = ts;
        let rp = te - 1;
        if toks[lp].kind != T::LPar || toks[rp].kind != T::RPar {
            continue;
        }
        if !f.text(n).contains(&b'\n') {
            if lp + 1 < rp && toks[lp].end < toks[lp + 1].start && !has_comment_between(f, toks[lp].end, toks[lp + 1].start) {
                if !supp.suppressed(toks[lp].end, "standard:parameter-list-spacing") {
                    edits.push(Edit { start: toks[lp].end as usize, end: toks[lp + 1].start as usize, replacement: String::new() });
                }
            }
            if rp > lp + 1 && toks[rp - 1].end < toks[rp].start && !has_comment_between(f, toks[rp - 1].end, toks[rp].start) {
                if !supp.suppressed(toks[rp - 1].end, "standard:parameter-list-spacing") {
                    edits.push(Edit { start: toks[rp - 1].end as usize, end: toks[rp].start as usize, replacement: String::new() });
                }
            }
        }
        // Single-space after comma and no space before comma inside the parameter list.
        for i in (lp + 1)..rp {
            if toks[i].kind == T::Comma {
                if toks[i - 1].end < toks[i].start && !has_comment_between(f, toks[i - 1].end, toks[i].start) {
                    if !supp.suppressed(toks[i - 1].end, "standard:parameter-list-spacing") {
                        edits.push(Edit { start: toks[i - 1].end as usize, end: toks[i].start as usize, replacement: String::new() });
                    }
                }
                if i + 1 < rp && !has_comment_between(f, toks[i].end, toks[i + 1].start) {
                    let gap = &f.src[toks[i].end as usize..toks[i + 1].start as usize];
                    if !gap.contains(&b'\n') && gap != b" " && !supp.suppressed(toks[i].end, "standard:parameter-list-spacing") {
                        edits.push(Edit { start: toks[i].end as usize, end: toks[i + 1].start as usize, replacement: " ".to_string() });
                    }
                }
            }
        }
    }
}
