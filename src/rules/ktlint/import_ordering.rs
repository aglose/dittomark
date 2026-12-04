//! `standard:import-ordering` (`ImportOrderingRule`): imports out of the order of
//! `ij_kotlin_imports_layout` (by default `*,java.**,javax.**,kotlin.**,^`, and `*` in
//! `android_studio`), blank lines between them where the layout has none (or none where it has a
//! `|`), and imports that repeat another one.
//!
//! In check mode: each repeated directive (by its text, with the comments after it on its line) is
//! reported where it starts; the list is reported once, at its start, when it has a comment on a
//! line of its own between two imports (whatever the order), when the imports sorted by layout
//! entry and then by path differ from the imports as written (a blank line counts as an element,
//! `"\n\n"` exactly), or when two imports share a line (with the `*` and the default layouts only).

use super::imports::{find_import_index, import_path, parse_imports_layout, ImportPath, PatternEntry};
use super::CodeStyle;
use crate::rules::prelude::*;
use crate::rules::psi::trailing_end;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const IDEA: &str = "*,java.**,javax.**,kotlin.**,^";
const IDEA_MESSAGE: &str =
    "Imports must be ordered in lexicographic order without any empty lines in-between with \"java\", \"javax\", \"kotlin\" and aliases in the end";
const ASCII_MESSAGE: &str = "Imports must be ordered in lexicographic order without any empty lines in-between";
const CUSTOM_MESSAGE: &str = "Imports must be ordered according to the pattern specified in .editorconfig";

/// An element of the import list as ktlint keeps it: an import directive (by index), or white
/// space with more than one line break (its text, line breaks normalised).
#[derive(PartialEq)]
enum Item {
    Import(usize),
    Blank(String),
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:import-ordering")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportList]
    }

    fn node(&self, f: &KtFile, list: u32, out: &mut Sink) {
        let tree = f.tree;
        let ec = super::props(out);
        let idea = parse_imports_layout(IDEA).unwrap();
        let ascii = parse_imports_layout("*").unwrap();
        let default = if ec.code_style() == CodeStyle::AndroidStudio { ascii.clone() } else { idea.clone() };
        let layout = match ec.get("ij_kotlin_imports_layout") {
            None => default,
            Some(v) if v.trim().is_empty() => default,
            Some("idea") => idea.clone(),
            Some("ascii") => ascii.clone(),
            Some(v) => parse_imports_layout(v).unwrap_or(default),
        };
        let message = if layout == idea {
            IDEA_MESSAGE
        } else if layout == ascii {
            ASCII_MESSAGE
        } else {
            CUSTOM_MESSAGE
        };

        // The directives, each with where it ends in the compiler's tree (the comments after it on
        // its line are its own), and its path.
        let mut dirs: Vec<(u32, u32, ImportPath)> = Vec::new();
        for d in tree.children(list) {
            if tree.k(d) != K::ImportDirective {
                return;
            }
            let Some(path) = import_path(f, d) else { return };
            let (s, e) = f.span(d);
            let next = tree.tok_end[d as usize];
            let limit = if (next as usize) < f.lexed.toks.len() { f.tok(next).start } else { f.src.len() as u32 };
            dirs.push((s, trailing_end(f, e, limit), path));
        }
        if dirs.is_empty() {
            return;
        }

        // Walk the list's children: directives, and between them white space and comments.
        let mut items: Vec<Item> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        let mut has_comments = false;
        let mut too_much_whitespace = false;
        let mut duplicates: Vec<(u32, String)> = Vec::new();
        for (i, (s, e, _)) in dirs.iter().enumerate() {
            if i > 0 {
                let from = dirs[i - 1].1;
                let mut at = from;
                for c in crate::kotlin::leaves::comments_in(f, from, *s) {
                    let cm = f.lexed.comments[c as usize];
                    if cm.kind == CommentKind::KDoc {
                        return;
                    }
                    has_comments = true;
                    ws(f, at, cm.start, &mut items, &mut too_much_whitespace);
                    at = cm.end;
                }
                ws(f, at, *s, &mut items, &mut too_much_whitespace);
            }
            let text = normalise(&f.src[*s as usize..*e as usize]);
            if seen.contains(&text) {
                duplicates.push((*s, text));
            } else {
                seen.push(text);
                items.push(Item::Import(i));
            }
        }
        for (off, text) in duplicates {
            out.ktlint(off, format!("Duplicate '{text}' found"));
        }
        let list_start = dirs[0].0;
        if has_comments {
            out.ktlint(list_start, format!("{message} -- no autocorrection due to comments in the import list"));
            return;
        }

        // The unique imports sorted (stably) by layout entry, then by path without backticks; a
        // blank line between two whose entries have a `|` between them.
        let mut unique: Vec<(i32, Vec<u16>, usize)> = items
            .iter()
            .filter_map(|it| match it {
                Item::Import(i) => {
                    let p = &dirs[*i].2;
                    Some((find_import_index(&layout, p), p.display().replace('`', "").encode_utf16().collect(), *i))
                }
                Item::Blank(_) => None,
            })
            .collect();
        unique.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut expected: Vec<Item> = Vec::new();
        let mut prev: Option<i32> = None;
        for (index, _, i) in &unique {
            if let Some(p) = prev {
                if ((p + 1)..*index).any(|k| layout[k as usize] == PatternEntry::blank_line()) {
                    expected.push(Item::Blank("\n\n".to_string()));
                }
            }
            expected.push(Item::Import(*i));
            prev = Some(*index);
        }
        let custom = layout != idea && layout != ascii;
        if items != expected || (too_much_whitespace && !custom) {
            out.ktlint(list_start, message);
        }
    }
}

/// The white space between two children of the list: a blank line goes into the items, white
/// space without a line break is noted.
fn ws(f: &KtFile, from: u32, to: u32, items: &mut Vec<Item>, too_much: &mut bool) {
    if to <= from {
        return;
    }
    let text = normalise(&f.src[from as usize..to as usize]);
    let breaks = text.matches('\n').count();
    if breaks > 1 {
        items.push(Item::Blank(text));
    } else if breaks == 0 {
        *too_much = true;
    }
}

/// Text as ktlint reads it: `\r\n` and `\r` are line breaks `\n`.
fn normalise(b: &[u8]) -> String {
    String::from_utf8_lossy(b).replace("\r\n", "\n").replace('\r', "\n")
}
