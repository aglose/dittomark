//! lint's `WearMaterialThemeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearMaterialThemeDetector.kt` (and
//! `WearDetector.kt`, its base).
//! Issues:
//! - WearMaterialTheme: Using not non-Wear MaterialTheme in a Wear OS project (xml-cross)
//!
//! In a Wear OS project (the merged manifest's root has a `<uses-feature
//! android:name="android.hardware.type.watch">` child), each Kotlin import whose imported
//! reference reads `androidx.compose.material.MaterialTheme` or
//! `androidx.compose.material3.MaterialTheme` (as written, an alias aside) is reported at the
//! import directive. Imports are noted as facts and the project is decided in `finish`:
//!
//! - lint's command-line layout analyses globally: the main project's merged manifest, which is
//!   the root `AndroidManifest.xml`.
//! - a Gradle build analyses each module on its own: the module's merged manifest, made of its
//!   manifests and those of the modules it depends on. A `<uses-feature>` the merger could drop
//!   (one with `tools:node`) is not decided; libraries' (AARs') manifests are not seen.
//!
//! Java sources are not parsed by greenlight: their imports are not checked.

use crate::rules::prelude::*;

use super::foreground_service_permission::depends_on;

pub const IMPLEMENTED: bool = true;

pub static WEAR_MATERIAL_THEME: RuleMeta = RuleMeta {
    id: "WearMaterialTheme",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_MATERIAL_THEME];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An import of a non-Wear `MaterialTheme`: `a` the imported reference's text.
const IMPORT: u16 = 1;

/// A watch `<uses-feature>` child of a manifest's root; `n` = 1 if it has a `tools:node`.
const WATCH: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `importReference.sourcePsi.text`: the path as written, without `import`, the alias, a
        // trailing `.*` or `;`.
        let range = f.tok_range(n);
        let (mut first, mut last) = (None, None);
        for i in range.start + 1..range.end {
            match f.tok_text(i) {
                b"as" | b";" => break,
                b"*" => {
                    // A star import's reference is the path before `.*`.
                    if let (Some(fi), Some(l)) = (first, last) {
                        last = (l > fi && f.tok_text(l) == b".").then(|| l - 1).or(Some(l));
                    }
                    break;
                }
                _ => {
                    first.get_or_insert(i);
                    last = Some(i);
                }
            }
        }
        let (Some(first), Some(last)) = (first, last) else { return };
        let text = &f.src[f.tok(first).start as usize..f.tok(last).end as usize];
        if text == b"androidx.compose.material.MaterialTheme" || text == b"androidx.compose.material3.MaterialTheme" {
            out.fact(IMPORT, n, f.span(n).0, text, b"", b"", 0);
        }
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        for e in f.children(root) {
            // `tagName == "uses-feature"`, and `getAttributeNS(…).equals(FEATURE_WATCH)`.
            if f.name(e) != b"uses-feature" {
                continue;
            }
            if f.attr_uri(e, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == b"android.hardware.type.watch") {
                let node = f.tools_attr(e, b"node").is_some() as u64;
                out.fact(WATCH, e, f.elem(e).start, b"", b"", b"", node);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let imports = p.own(IMPORT);
        if imports.is_empty() {
            return;
        }
        let watches = p.own(WATCH);
        for fact in imports {
            let wear = if p.module_info(fact.file).is_none() {
                watches.iter().any(|w| p.path(w.file) == "AndroidManifest.xml")
            } else {
                let module = p.module(fact.file);
                let mine: Vec<&Fact> = watches.iter().filter(|w| p.module(w.file) == module || depends_on(p, module, p.module(w.file))).collect();
                if mine.iter().any(|w| w.n != 0) {
                    continue;
                }
                !mine.is_empty()
            };
            if wear {
                let imported = p.str(fact.a);
                out.report(&WEAR_MATERIAL_THEME, fact, format!("Don't use `{imported}` in a Wear OS project; use `androidx.wear.compose.material3.MaterialTheme` instead"));
            }
        }
    }
}
