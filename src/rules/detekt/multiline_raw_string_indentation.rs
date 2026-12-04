//! detekt `MultilineRawStringIndentation` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/MultilineRawStringIndentation.kt
//! Default options: {"indentSize": 4, "trimmingMethods": ["trimIndent", "trimMargin"]}

use super::trim_multiline_raw_string::{is_raw_string_with_line_break, is_trimmed};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MultilineRawStringIndentation",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    indent_size: i64,
    trimming_methods: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { indent_size: 4, trimming_methods: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

#[inline]
fn is_tab_char(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// detekt's `countIndent`: the leading spaces and tabs, each counting one.
fn count_indent(line: &[u8]) -> i64 {
    line.iter().take_while(|&&b| is_tab_char(b)).count() as i64
}

/// A line of the file, 1-based, without its line break.
fn line<'a>(f: &KtFile<'a>, number: u32) -> &'a [u8] {
    let starts = &f.lexed.line_starts;
    let start = starts[(number - 1) as usize] as usize;
    let mut end = starts.get(number as usize).map_or(f.src.len(), |&next| next as usize - 1);
    if end > start && f.src[end - 1] == b'\r' {
        end -= 1;
    }
    &f.src[start..end.max(start)]
}

/// Kotlin's `String.isBlank()`: every character is `Char.isWhitespace()`.
fn is_blank(line: &[u8]) -> bool {
    match std::str::from_utf8(line) {
        Ok(s) => s.chars().all(|c| {
            matches!(c, '\t'..='\r' | '\u{1C}'..='\u{20}' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}')
        }),
        Err(_) => false,
    }
}

/// detekt's `isSurroundedByLineBreaks`: only spaces and tabs between the opening quotes and the
/// first line break, and between the last line break and the closing quotes.
///
/// The compiler reads every line break as `\n`, so a `\r\n` here is one line break.
fn is_surrounded_by_line_breaks(f: &KtFile, s: u32) -> bool {
    let toks = f.tok_range(s);
    if toks.len() < 2 || f.tok(toks.end - 1).kind != T::CloseQuote {
        return false;
    }
    let content = &f.src[f.tok(toks.start).end as usize..f.tok(toks.end - 1).start as usize];
    let mut head = content.iter().skip_while(|&&b| is_tab_char(b));
    let opens = match head.next() {
        Some(b'\n') => true,
        Some(b'\r') => head.next() == Some(&b'\n'),
        _ => false,
    };
    let closes = content.iter().rev().find(|&&b| !is_tab_char(b)) == Some(&b'\n');
    opens && closes
}

fn message(desired_indent: i64, current_indent: i64) -> String {
    format!("The indentation should be {desired_indent} but it is {current_indent}.")
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.indent_size = cfg.int("indentSize", 4);
        self.trimming_methods = cfg.list("trimmingMethods", &["trimIndent", "trimMargin"]);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_raw_string_with_line_break(f, n) || !is_trimmed(f, n, &self.trimming_methods) {
            return;
        }
        if !is_surrounded_by_line_breaks(f, n) {
            out.node(f, n, "A multiline raw string should start with a break line and should end with another");
            return;
        }

        let starts = &f.lexed.line_starts;
        let first_line = f.start_line(n);
        let last_line = f.end_line(n);
        // The indentation of the line the string opens on, whatever else is on that line.
        let base_indent = count_indent(line(f, first_line));

        // The content: every line strictly between the opening and the closing one.
        let desired = base_indent + self.indent_size;
        if first_line + 1 < last_line {
            let content = first_line + 1..last_line;
            let (mut too_little, mut exact, mut min) = (false, false, i64::MAX);
            for number in content.clone() {
                let text = line(f, number);
                let indent = count_indent(text);
                too_little |= !text.is_empty() && indent < desired;
                exact |= indent == desired;
                min = min.min(indent);
            }
            if too_little {
                // Each line with too little indentation, at its first character after the
                // indentation; a line of nothing but whitespace, at its start.
                for number in content.clone() {
                    let text = line(f, number);
                    let indent = count_indent(text);
                    if !text.is_empty() && indent < desired {
                        let column = if is_blank(text) { 0 } else { indent };
                        out.at(n, starts[(number - 1) as usize] + column as u32, message(desired, indent));
                    }
                }
            } else if !exact {
                // Every line is indented too much: one finding for the whole content, from the
                // desired column of its first line to the end of its last.
                //
                // Quirk: the indentation it names is the smallest of all the content's lines, an
                // empty line's 0 included.
                let start = starts[first_line as usize];
                let first = line(f, first_line + 1);
                if (first.len() as i64) < desired {
                    // The first line is empty, so the desired column is past its end. detekt
                    // computes the finding's text range all the same, and when the whole content
                    // is shorter than the desired indentation (a few empty lines and nothing
                    // else) that range ends before it starts and detekt throws, failing the run:
                    // there is nothing to reproduce.
                    let length: i64 = content.clone().map(|number| line(f, number).len() as i64 + 1).sum();
                    if length - 1 < desired {
                        return;
                    }
                    // Not reproduced: otherwise detekt reports line and column as computed, a
                    // column the line does not have. A finding here is a byte offset, so the
                    // nearest it can say is the end of that line: right line, wrong column.
                }
                let column = desired.clamp(0, first.len() as i64);
                out.at(n, start + column as u32, message(desired, min));
            }
        }

        // The closing quotes: indented as the line the string opens on.
        let closing = count_indent(line(f, last_line));
        if closing != base_indent {
            let column = closing.min(base_indent);
            out.at(n, starts[(last_line - 1) as usize] + column as u32, message(base_indent, closing));
        }
    }
}
