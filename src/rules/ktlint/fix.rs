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

    for _ in 0..8 {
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
            fix_curly_spacing(&f, &supp, &mut edits);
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
        if rule_active(props, only, "standard:no-multi-spaces") {
            fix_no_multi_spaces(&f, &supp, &mut edits);
        }

        match apply_edits(&cur, edits) {
            Some((next, n)) => {
                cur = next;
                total_edits += n;
                passes += 1;
            }
            None => break,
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

fn has_comment_between(f: &KtFile, a: u32, b: u32) -> bool {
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

fn fix_no_empty_first_line_in_method_block(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    for n in 0..f.tree.len() {
        if f.tree.k(n) == K::Block && f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Fun) {
            remove_empty_first_line_after_lbrace(f, n, "standard:no-empty-first-line-in-method-block", supp, edits);
        }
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
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::ClassBody {
            continue;
        }
        let Some(parent) = tree.parent_of(n) else { continue };
        if !matches!(tree.k(parent), K::Class | K::ObjectDeclaration) {
            continue;
        }
        // Must have only `{` and `}` tokens and no comments inside.
        let ts = tree.tok_start[n as usize];
        let te = tree.tok_end[n as usize];
        if te != ts + 2 || f.tok(ts).kind != T::LBrace || f.tok(ts + 1).kind != T::RBrace {
            continue;
        }
        let (s, e) = f.span(n);
        if has_comment_between(f, s, e) || supp.suppressed(s, "standard:no-empty-class-body") {
            continue;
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
        // Class/object supertype `:` has a space before; type annotation `:` has no space before.
        let is_supertype_colon = (0..f.tree.len()).any(|n| {
            f.tree.k(n) == K::SuperTypeList && f.span(n).0 >= tok.end && {
                let p = f.tree.parent_of(n).unwrap_or(0);
                f.span(p).0 <= tok.start && tok.end <= f.span(n).0
            }
        });
        if is_supertype_colon {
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

fn fix_curly_spacing(f: &KtFile, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind == T::LBrace && i > 0 {
            if supp.suppressed(tok.start, "standard:curly-spacing") {
                continue;
            }
            let prev = toks[i - 1];
            if !matches!(prev.kind, T::LPar | T::LBracket | T::LBrace | T::LongTemplateStart) {
                ensure_single_space_between(f, prev.end, tok.start, edits);
            }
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
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if matches!(tok.kind, T::Dot | T::SafeAccess) && i > 0 && i + 1 < toks.len() {
            if supp.suppressed(tok.start, "standard:dot-spacing") {
                continue;
            }
            ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
            ensure_no_space_between(f, tok.end, toks[i + 1].start, edits);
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
    let toks = &f.lexed.toks;
    for (i, tok) in toks.iter().enumerate() {
        if tok.kind == T::ColonColon && i > 0 && i + 1 < toks.len() {
            if supp.suppressed(tok.start, "standard:double-colon-spacing") {
                continue;
            }
            if !matches!(toks[i - 1].kind, T::LPar | T::LBracket | T::Comma | T::Eq | T::Return) {
                ensure_no_space_between(f, toks[i - 1].end, tok.start, edits);
            }
            ensure_no_space_between(f, tok.end, toks[i + 1].start, edits);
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

// Keep CommentKind imported cleanly if needed later; remove unused warning.
const _: fn(CommentKind) = |_| {};
