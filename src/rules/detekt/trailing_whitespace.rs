//! detekt `TrailingWhitespace` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/TrailingWhitespace.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "TrailingWhitespace",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        const FILE: u32 = 0;
        let src = f.src;
        let starts = &f.lexed.line_starts;
        let toks = f.toks();
        // The tokens before the last reported candidate, and how many strings were open after
        // them. Only advanced when a line does end with whitespace.
        let mut t = 0;
        let mut open_strings = 0i32;
        for (index, &start) in starts.iter().enumerate() {
            let start = start as usize;
            // The line without its terminator (`\n` or `\r\n`).
            let mut end = match starts.get(index + 1) {
                Some(&next) => next as usize - 1,
                None => src.len(),
            };
            if end > start && end < src.len() && src[end - 1] == b'\r' {
                end -= 1;
            }
            if end <= start || !matches!(src[end - 1], b' ' | b'\t') {
                continue;
            }
            let mut ws = end - 1;
            while ws > start && matches!(src[ws - 1], b' ' | b'\t') {
                ws -= 1;
            }
            // detekt looks up "the element at the end of the line" and stays silent if it is part
            // of a string: `KtStringTemplateEntry` is searched for among *all* its parents. The
            // element is the leaf at the line break or the first one after it, which comes down
            // to: the line break is inside a string — in the text of a raw string, or anywhere
            // inside a `${…}` (code and comments included), however deeply nested. At the very
            // end of the file there is no element, so the line is always reported.
            if end < src.len() {
                // Up to and including the `\n`: the lexer ends an unterminated one-line string
                // with an empty closing quote at the line break (at its `\r` or `\n`), and then the
                // line break is outside the string, as in PSI.
                let nl = starts[index + 1] as usize - 1;
                while t < toks.len() && (toks[t].start as usize) <= nl {
                    match toks[t].kind {
                        T::OpenQuote => open_strings += 1,
                        T::CloseQuote => open_strings -= 1,
                        _ => {}
                    }
                    t += 1;
                }
                if open_strings > 0 {
                    continue;
                }
            }
            out.at(FILE, ws as u32, format!("Line {} ends with a whitespace.", index + 1));
        }
    }
}
