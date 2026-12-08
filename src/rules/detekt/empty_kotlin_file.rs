//! detekt `EmptyKotlinFile` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyKotlinFile.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyKotlinFile",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// Kotlin's `Char.isWhitespace()`, which `isBlank` uses: Java's `Character.isWhitespace` or
/// `Character.isSpaceChar`. All of them are in the Basic Multilingual Plane.
fn is_kotlin_whitespace(c: char) -> bool {
    matches!(c,
        '\u{9}'..='\u{d}' | '\u{1c}'..='\u{20}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

/// `isBlank`, leaving at the first character that is not whitespace.
fn is_blank(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            if !is_kotlin_whitespace(b as char) {
                return false;
            }
            i += 1;
            continue;
        }
        let len = match b {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            _ => return false,
        };
        match bytes.get(i..i + len).and_then(|c| std::str::from_utf8(c).ok()).and_then(|c| c.chars().next()) {
            Some(c) if is_kotlin_whitespace(c) => i += len,
            _ => return false,
        }
    }
    true
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        if tree.len() == 0 {
            return;
        }
        // `file.text` without the range of the package directive is blank. The text PSI sees has
        // no byte-order mark. The directive's range is the compiler's, modifiers and annotations
        // written before `package`, a swallowed bad token and the `;` after it included.
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        let package = tree.child(0, K::PackageDirective);
        let (start, end) = package.map_or((bom, bom), |p| {
            let (s, e) = f.span(p);
            (s as usize, e as usize)
        });
        if start < bom || !is_blank(&f.src[bom..start]) || !is_blank(&f.src[end..]) {
            return;
        }
        // `Entity.atPackageOrFirstDecl`: at the package directive. PSI always has one; when none
        // is written it is an empty element at the very start of the file, before any whitespace.
        let name = f.path.rsplit('/').next().unwrap_or(f.path);
        let msg = format!("The empty Kotlin file {name} can be removed.");
        // `@Suppress` among the directive's own modifiers applies, as detekt finds it there.
        // (The engine's columns do not count a byte-order mark, as detekt's do not.)
        out.at(package.unwrap_or(0), start as u32, msg);
        out.sig_node(0);
    }
}
