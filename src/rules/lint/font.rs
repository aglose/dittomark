//! lint's `FontDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FontDetector.java`.
//! Issues:
//! - FontValidation: Validation of font files (gradle)
//!
//! On `<font-family>` and `<font>` elements of `res/font` files that declare a downloadable font
//! (any `fontProviderAuthority`/`Query`/`Package`/`Certs` attribute in the android or res-auto
//! namespace), in this order:
//! - a `<font>` child: "A downloadable font cannot have a `<font>` sub tag", and nothing else;
//! - attributes in the namespace the minSdk does not use (the first one present, in the order
//!   authority, query, package, certs): android ones below API 28, app ones from 28 on
//!   (a warning);
//! - an authority other than the one provider lint knows (`com.google.android.gms.fonts`):
//!   "Unknown font provider authority"; with a known provider, a package other than its
//!   `com.google.android.gms` and an empty query;
//! - missing attributes of the namespace the minSdk uses ("Missing required attribute(s)").
//!
//! The minSdk is the main project's: the manifest's (lint's command-line layout), or for a file in
//! a Gradle module the literal its build script states; a module whose minSdk greenlight cannot read
//! gets none of the findings that depend on it.
//!
//! Not ported (the findings are missed): the provider query's syntax errors (`QueryResolver`'s
//! parsers, in sdk-common), the font names a query asks for that the provider's font directory
//! does not list or matches only approximately ("Unknown font: …", "No exact match found for: …",
//! which depend on the directory the SDK has downloaded), and an appcompat older than 26.0.0
//! (`checkSupportLibraryVersion`, from the resolved dependencies).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static FONT_VALIDATION: RuleMeta = RuleMeta {
    id: "FontValidation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["FontValidationWarning", "FontValidationError"],
};

pub static ISSUES: &[&RuleMeta] = &[&FONT_VALIDATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An attribute in an unexpected namespace, at it: `n` 1 for an android one (reported below 28),
/// 0 for an app one (reported from 28).
const UNEXPECTED_NAMESPACE: u16 = 1;
/// Missing attributes, at the element: `a` the message, `n` 1 for app ones (reported up to 27),
/// 0 for android ones (reported from 28).
const MISSING: u16 = 2;

const ATTRS: [&[u8]; 4] = [b"fontProviderAuthority", b"fontProviderQuery", b"fontProviderPackage", b"fontProviderCerts"];
const GOOGLE_AUTHORITY: &[u8] = b"com.google.android.gms.fonts";
const GOOGLE_PACKAGE: &[u8] = b"com.google.android.gms";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Font]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["font-family", "font"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let android: [Option<&Attr>; 4] = ATTRS.map(|n| f.attr_uri(e, ANDROID_URI, n));
        let app: [Option<&Attr>; 4] = ATTRS.map(|n| f.attr_uri(e, AUTO_URI, n));
        let first_android = android.iter().flatten().next().copied();
        let first_app = app.iter().flatten().next().copied();
        if first_android.is_none() && first_app.is_none() {
            return;
        }
        // `reportMisplacedFontTag`: the first child element named `font`.
        if let Some(font) = f.children(e).find(|&c| f.name(c) == b"font") {
            out.report_element(&FONT_VALIDATION, f, font, "A downloadable font cannot have a `<font>` sub tag");
            return;
        }
        // `reportUnexpectedNamespace`: kept or dropped by the minSdk in `finish`.
        if let Some(a) = first_android {
            out.fact(UNEXPECTED_NAMESPACE, e, a.name_start, b"", b"", b"", 1);
        }
        if let Some(a) = first_app {
            out.fact(UNEXPECTED_NAMESPACE, e, a.name_start, b"", b"", b"", 0);
        }
        // `reportUnknownProvider`: the android authority if there is one, else the app one.
        let authority = android[0].or(app[0]);
        let provider_known = match authority {
            Some(a) if f.value(a).as_ref() != GOOGLE_AUTHORITY => {
                report_value(f, e, a, "Unknown font provider authority", out);
                false
            }
            Some(_) => true,
            None => false,
        };
        if provider_known {
            // `reportUnknownPackage`
            let pkg = match (android[2], app[2]) {
                (Some(a), _) if f.value(a).as_ref() != GOOGLE_PACKAGE => Some(a),
                (_, Some(a)) if f.value(a).as_ref() != GOOGLE_PACKAGE => Some(a),
                _ => None,
            };
            if let Some(a) = pkg {
                report_value(f, e, a, "Unexpected font provider package", out);
            }
            // `reportQueryProblem`: only the empty query is decided here.
            if let Some(q) = android[1].or(app[1]) {
                if f.value(q).is_empty() {
                    out.report_attr(&FONT_VALIDATION, e, q, "Missing provider query");
                }
            }
        }
        // `reportMissingAttribute`
        for (attrs, first, prefix, is_app) in [(&app, first_app, "app", true), (&android, first_android, "android", false)] {
            if first.is_none() {
                continue;
            }
            let missing: Vec<&str> = attrs.iter().zip(ATTRS).filter(|(a, _)| a.is_none()).map(|(_, n)| std::str::from_utf8(n).unwrap_or("")).collect();
            if missing.is_empty() {
                continue;
            }
            let noun = if missing.len() == 1 { "attribute" } else { "attributes" };
            let msg = format!("Missing required {noun}: {prefix}:{}", missing.join(&format!(", {prefix}:")));
            out.fact(MISSING, e, f.element_location(e), msg.as_bytes(), b"", b"", is_app as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let min_sdk = |file: u32| -> Option<u32> {
            if p.module(file) == u32::MAX {
                Some(p.min_sdk)
            } else {
                p.module_info(file).and_then(|m| m.min_sdk)
            }
        };
        for fact in p.own(UNEXPECTED_NAMESPACE) {
            let Some(sdk) = min_sdk(fact.file) else { continue };
            let android = fact.n == 1;
            // Below 28 the android attributes are unexpected (use `app:`), from 28 the app ones.
            if android != (sdk < 28) {
                continue;
            }
            let prefix = if android { "app" } else { "android" };
            out.report_with(&FONT_VALIDATION, fact, Some(Severity::Warning), format!("For `minSdkVersion`={sdk} only `{prefix}:` attributes should be used"));
        }
        for fact in p.own(MISSING) {
            let Some(sdk) = min_sdk(fact.file) else { continue };
            if (fact.n == 1) == (sdk <= 27) {
                out.report(&FONT_VALIDATION, fact, p.str(fact.a));
            }
        }
    }
}

/// `context.getValueLocation(attr)`: the name's line when the value starts on a later one.
fn report_value(f: &XmlFile, e: u32, a: &Attr, msg: &str, out: &mut Sink) {
    let (line, col) = f.value_line_col(a);
    out.report_line_col(&FONT_VALIDATION, e, line, col, msg);
}
