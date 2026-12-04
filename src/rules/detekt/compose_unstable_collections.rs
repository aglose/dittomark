//! compose-rules' `UnstableCollections` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_common::{is_composable, matches_generic};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnstableCollections",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// Kotlin's `replaceFirstChar { if (it.isLowerCase()) it.titlecase(Locale.getDefault()) else it.toString() }`.
/// Exact for ASCII and for the letters whose title case is their upper case; the four digraph
/// letters with a distinct title case and the Georgian letters (which Java leaves as they are)
/// are special-cased.
fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    let Some(c) = chars.next() else { return String::new() };
    // `replaceFirstChar` sees one UTF-16 unit: of a supplementary letter, a high surrogate, which
    // is not lower case.
    if (c as u32) > 0xFFFF || !java::is_lower_case(c) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    match c {
        '\u{1C4}'..='\u{1C6}' => out.push('\u{1C5}'),
        '\u{1C7}'..='\u{1C9}' => out.push('\u{1C8}'),
        '\u{1CA}'..='\u{1CC}' => out.push('\u{1CB}'),
        '\u{1F1}'..='\u{1F3}' => out.push('\u{1F2}'),
        '\u{10D0}'..='\u{10FA}' | '\u{10FD}'..='\u{10FF}' => out.push(c),
        // Kotlin keeps the whole upper case of `ŉ` (`ʼN`), unlike every other one-to-many one.
        '\u{149}' => out.push_str("\u{2BC}N"),
        _ => {
            let mut up = c.to_uppercase();
            if let Some(first) = up.next() {
                out.push(first);
            }
            // A one-to-many upper case keeps its first letter and lowercases the rest.
            for rest in up {
                out.extend(rest.to_lowercase());
            }
        }
    }
    out.push_str(chars.as_str());
    out
}

fn create_error_message(ty: &str, raw_type: &str, variable: &str) -> String {
    format!(
        "The Compose Compiler cannot infer the stability of a parameter if a {ty} is used in it, even if the item type is stable.\n\
You should use Kotlinx Immutable Collections instead: `{variable}: Immutable{ty}` or create an `@Immutable` wrapper for this class: `@Immutable data class {cap}{raw_type}(val items: {ty})`\n\
See https://mrmans0n.github.io/compose-rules/rules/#avoid-using-unstable-collections for more information.",
        cap = capitalized(variable)
    )
}

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable(f, n) {
            return;
        }
        for p in value_params(f, n) {
            let Some(t) = f.tree.child(p, K::TypeReference) else { continue };
            let text = f.text(t);
            // `isTypeUnstableCollection`: the whole text matches `Set<.*>\??`, `List<.*>\??` or
            // `Map<.*>\??`; `rawType` (the text with `<.*>\??` replaced) is then the part
            // before the first `<`.
            let raw = if matches_generic(text, b"Set") {
                "Set"
            } else if matches_generic(text, b"List") {
                "List"
            } else if matches_generic(text, b"Map") {
                "Map"
            } else {
                continue;
            };
            let variable = f.name(p).map_or("<no name provided>", |nm| std::str::from_utf8(nm).unwrap_or(""));
            let msg = create_error_message(f.text_str(t), raw, variable);
            out.node(f, t, msg);
        }
    }
}
