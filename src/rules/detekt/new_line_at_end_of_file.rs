//! detekt `NewLineAtEndOfFile` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/NewLineAtEndOfFile.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NewLineAtEndOfFile",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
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
        // The compiler's text of a file has no byte-order mark, and its line separators are all
        // `\n` (a lone `\r` counts as one too).
        let text = f.src.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(f.src);
        match text.last() {
            None | Some(b'\n') | Some(b'\r') => {}
            Some(_) => {
                // Reported at the end of the file (the column after the last character), about
                // the file itself.
                let name = f.path.rsplit(['/', '\\']).next().unwrap_or(f.path);
                out.at(0, f.src.len() as u32, format!("The file {name} is not ending with a new line."));
            }
        }
    }
}
