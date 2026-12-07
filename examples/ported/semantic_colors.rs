//! A lint detector ported to `dittomark::api::lint`: "use semantic theme colour tokens, not raw
//! palette colours". XML attributes and elements.
//!
//! The original (Kotlin, lint 8.x):
//!
//! ```kotlin
//! class SemanticColorDetector : ResourceXmlDetector() {
//!     override fun appliesTo(folderType: ResourceFolderType) = folderType in setOf(
//!         ResourceFolderType.LAYOUT, ResourceFolderType.DRAWABLE, ResourceFolderType.VALUES, ResourceFolderType.COLOR)
//!
//!     override fun getApplicableAttributes() = COLOR_ATTRIBUTES
//!
//!     override fun visitAttribute(context: XmlContext, attribute: Attr) {
//!         if (attribute.namespaceURI == TOOLS_URI) return
//!         val palette = paletteName(attribute.value) ?: return
//!         context.report(ISSUE, attribute, context.getValueLocation(attribute),
//!             "Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/$palette`")
//!     }
//!
//!     override fun getApplicableElements() = listOf(TAG_ITEM)
//!
//!     override fun visitElement(context: XmlContext, element: Element) {
//!         if (context.resourceFolderType != ResourceFolderType.VALUES) return
//!         val name = element.getAttribute(ATTR_NAME).substringAfter(':')
//!         if (name !in COLOR_ATTRIBUTES) return
//!         val palette = paletteName(element.textContent.trim()) ?: return
//!         context.report(ISSUE, element, context.getLocation(element),
//!             "Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/$palette`")
//!     }
//!
//!     // `blue_500`, `grey_50`, `palette_brand`: the palette's own names.
//!     private fun paletteName(value: String): String? {
//!         val name = value.removePrefix("@color/").takeIf { it != value } ?: return null
//!         return name.takeIf { PALETTE.matches(it) }
//!     }
//!
//!     companion object {
//!         private val PALETTE = Regex("palette_\\w+|[a-z]+_\\d{2,3}")
//!         private val COLOR_ATTRIBUTES = listOf("textColor", "textColorHint", "background", "backgroundTint", "tint", "iconTint", "strokeColor", "cardBackgroundColor")
//!         val ISSUE = Issue.create("SemanticColorToken", "Use a semantic colour token", "…",
//!             Category.CORRECTNESS, 5, Severity.WARNING, Implementation(SemanticColorDetector::class.java, Scope.RESOURCE_FILE_SCOPE))
//!     }
//! }
//! ```

use dittomark::api::lint::*;

pub static ISSUE: Issue = Issue::create(
    "SemanticColorToken",
    "Use a semantic colour token",
    "Palette colours (`@color/blue_500`) do not follow the theme (dark mode, brand variants); use the theme's semantic tokens (`?attr/colorPrimary`) instead.",
    Category::CORRECTNESS,
    5,
    Severity::Warning,
);

static ISSUES: &[&Issue] = &[&ISSUE];

const COLOR_ATTRIBUTES: &[&str] = &["textColor", "textColorHint", "background", "backgroundTint", "tint", "iconTint", "strokeColor", "cardBackgroundColor"];

/// `blue_500`, `grey_50`, `palette_brand`: the palette's own names (`palette_\w+|[a-z]+_\d{2,3}`).
fn palette_name(value: &str) -> Option<&str> {
    let name = value.strip_prefix("@color/")?;
    let word = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if let Some(rest) = name.strip_prefix("palette_") {
        return word(rest).then_some(name);
    }
    let (family, shade) = name.rsplit_once('_')?;
    let palette = !family.is_empty() && family.bytes().all(|b| b.is_ascii_lowercase()) && (2..=3).contains(&shade.len()) && shade.bytes().all(|b| b.is_ascii_digit());
    palette.then_some(name)
}

fn message(palette: &str) -> String {
    format!("Use a semantic colour token (`?attr/…`) instead of the palette colour `@color/{palette}`")
}

pub struct SemanticColorDetector;

impl Detector for SemanticColorDetector {
    fn issues(&self) -> &'static [&'static Issue] {
        ISSUES
    }

    fn applies_to(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Drawable, XmlKind::Values, XmlKind::Color]
    }

    fn applicable_attributes(&self) -> &'static [&'static str] {
        COLOR_ATTRIBUTES
    }

    fn visit_attribute(&self, cx: &mut XmlContext, element: u32, attribute: &Attr) {
        let f = cx.file();
        if f.attr_ns_uri(element, attribute) == Some(dittomark::xml::TOOLS_URI) {
            return;
        }
        let value = f.value(attribute);
        let Some(palette) = palette_name(std::str::from_utf8(&value).unwrap_or("")) else { return };
        let at = cx.value_location(element, attribute);
        cx.report(&ISSUE, at, message(palette));
    }

    fn applicable_elements(&self) -> &'static [&'static str] {
        &["item"]
    }

    fn visit_element(&self, cx: &mut XmlContext, element: u32) {
        if cx.folder_type() != XmlKind::Values {
            return;
        }
        let f = cx.file();
        let name = f.attr_str(element, b"name").map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default();
        let local = name.rsplit(':').next().unwrap_or("");
        if !COLOR_ATTRIBUTES.contains(&local) {
            return;
        }
        let text = String::from_utf8_lossy(&f.text_content(element)).into_owned();
        let Some(palette) = palette_name(text.trim()) else { return };
        let at = cx.element_location(element);
        cx.report(&ISSUE, at, message(palette));
    }
}
