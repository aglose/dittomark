//! lint's `RtlDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RtlDetector.java`.
//! Issues: RtlHardcoded, RtlCompat, RtlSymmetry, RtlEnabled.
//!
//! What the detector says about an attribute depends on the element (which other attributes it
//! has) and on the project: its `minSdkVersion` and `targetSdkVersion`, and whether the app's
//! manifest lets right-to-left layout happen. lint reports each incident provisionally with the
//! conditions it needs and filters when it knows the project; here the attribute hook notes a
//! candidate as a fact, having decided what the element decides, and `finish` applies the
//! project's conditions and writes the message.
//!
//! The project's side, as lint has it:
//!
//! - **Right-to-left applies** when `targetSdkVersion` is at least 17 and the merged manifest's
//!   `<application>` does not say `android:supportsRtl="false"`. An application that says nothing
//!   counts as enabled (lint tests `!"false".equals(value)`), a value such as `@bool/rtl` too, and
//!   so does a manifest with no `<application>` at all (the merged manifest always has one). No
//!   manifest: does not apply.
//! - `minSdkVersion` is lintel's `min-sdk`. `targetSdkVersion` is what the module's build script
//!   sets in `defaultConfig` with a number, else the manifest's `<uses-sdk>`, else the
//!   `minSdkVersion`, which is also lint's fallback. In a Gradle build lint has both from the
//!   build model; a target set through a version catalog or a convention plugin lintel cannot
//!   read, and then takes to be at least 17 (the number matters only in the "Redundant
//!   attribute" message, which then prints the `minSdkVersion`). The lint command line refuses
//!   Gradle projects, so this part has no fixture.
//! - lint filters by the manifest of the app being analysed, merged with its libraries'. lintel
//!   has no dependency graph: it takes the main manifests of the whole tree together (the first
//!   `<application>` that sets `android:supportsRtl` decides), and the highest
//!   `targetSdkVersion`.
//!
//! Quirks kept, because they are what lint reports:
//!
//! - a padding or margin attribute whose opposite has the same value is skipped altogether
//!   (`paddingLeft="8dp" paddingRight="8dp"` gets no "consider replacing");
//! - below API 17 an old attribute without its start/end twin gets "Consider adding …" whether
//!   or not right-to-left applies (the one message that does not ask for it);
//! - the suggested old value is made by replacing `Start`/`End` in the *value* as well
//!   (`layout_toStartOf="@id/btnStart"` suggests `layout_toLeftOf="@id/btnLeft"`);
//! - any attribute value merely containing `left` or `right` counts for `gravity`.
//!
//! Kotlin: `Gravity.LEFT` / `Gravity.RIGHT`, where lint resolves the field to
//! `android.view.Gravity`; here by the file's imports (`Gravity`, an alias of it, the constant
//! itself, or the fully qualified name). Not reproduced: lint reports the reference *twice* when
//! it is in the value assigned to a synthetic property of a Java class (`view.gravity =
//! Gravity.LEFT`), because UAST shows it the value once more as the setter's argument; knowing
//! that `gravity` is such a property takes types. lintel reports it once. Java sources are not
//! read.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static RTL_COMPAT: RuleMeta = RuleMeta {
    id: "RtlCompat",
    origin: Origin::Lint,
    set: "Internationalization:Bidirectional Text",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static RTL_ENABLED: RuleMeta = RuleMeta {
    id: "RtlEnabled",
    origin: Origin::Lint,
    set: "Internationalization:Bidirectional Text",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RTL_SYMMETRY: RuleMeta = RuleMeta {
    id: "RtlSymmetry",
    origin: Origin::Lint,
    set: "Internationalization:Bidirectional Text",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RTL_HARDCODED: RuleMeta = RuleMeta {
    id: "RtlHardcoded",
    origin: Origin::Lint,
    set: "Internationalization:Bidirectional Text",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RTL_COMPAT, &RTL_ENABLED, &RTL_SYMMETRY, &RTL_HARDCODED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// API level in which right-to-left support was added.
const RTL_API: u32 = 17;

/// A finding that depends on the project: `n` is the kind (below) and flags; `a`, `b` what the
/// message needs (for most kinds the attribute's name as written and its value).
const CANDIDATE: u16 = 1;
/// The file uses right-to-left attributes (`textAlignment`, or a gravity of `start`/`end`).
const USES_RTL: u16 = 2;
/// The file has an `android:supportsRtl` attribute.
const SPECIFIES_RTL: u16 = 3;
/// A manifest: `a` is its `<application>`'s `android:supportsRtl`; `n` bit 0 says whether it has
/// one, and the bits from 8 up are `<uses-sdk>`'s `targetSdkVersion` plus one (0: not given).
const MANIFEST: u16 = 4;
/// A build script sets `targetSdk` in `defaultConfig`: `n`.
const GRADLE_TARGET: u16 = 5;

// Kinds of candidate.
/// `supportsRtl="true"`: needs a target of 17. At the value.
const K_TARGET: u64 = 1;
/// `textAlignment` without a gravity: `a` is the gravity to add.
const K_ALSO_GRAVITY: u64 = 2;
/// `textAlignment` and gravity disagree: `a` the gravity as written, `b` the one expected.
const K_INCONSISTENT: u64 = 3;
/// `gravity="left"`.
const K_GRAVITY: u64 = 4;
/// Padding on one side only.
const K_SYMMETRY: u64 = 5;
/// Left/right attribute next to its start/end twin.
const K_REDUNDANT: u64 = 6;
/// Left/right attribute alone, below API 17.
const K_ADD: u64 = 7;
/// Left/right attribute alone, from API 17.
const K_REPLACE: u64 = 8;
/// Start/end attribute alone, below API 17.
const K_ALSO_OLD: u64 = 9;
/// `Gravity.LEFT` in Kotlin.
const K_KOTLIN: u64 = 10;
const KIND_MASK: u64 = 0xff;
/// The file is in a folder for API 17 or later (`layout-v17`).
const F_V17: u64 = 1 << 8;
/// Left rather than right.
const F_LEFT: u64 = 1 << 9;

#[derive(Default)]
pub struct Check {
    /// The configured `minSdkVersion` (0: not told), to leave out candidates it rules out.
    min_sdk: u32,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Manifest]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &[
            "supportsRtl",
            "gravity",
            "layout_gravity",
            "textAlignment",
            "layout_alignParentLeft",
            "layout_alignParentStart",
            "layout_alignParentRight",
            "layout_alignParentEnd",
            "layout_marginLeft",
            "layout_marginStart",
            "layout_marginRight",
            "layout_marginEnd",
            "paddingLeft",
            "paddingStart",
            "paddingRight",
            "paddingEnd",
            "drawableLeft",
            "drawableStart",
            "drawableRight",
            "drawableEnd",
            "listPreferredItemPaddingLeft",
            "listPreferredItemPaddingStart",
            "listPreferredItemPaddingRight",
            "listPreferredItemPaddingEnd",
            "layout_toLeftOf",
            "layout_toStartOf",
            "layout_toRightOf",
            "layout_toEndOf",
            "layout_alignLeft",
            "layout_alignStart",
            "layout_alignRight",
            "layout_alignEnd",
        ]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if !f.is_android(a) {
            // Not a framework attribute: `MissingPrefix`'s business, if anyone's.
            return;
        }
        let name = f.local(a);
        let value = f.attr_value(a);
        // What the configured minSdkVersion allows: told nothing, everything.
        let below_17 = self.min_sdk == 0 || self.min_sdk < RTL_API;
        let from_17 = self.min_sdk == 0 || self.min_sdk >= RTL_API;
        match name {
            b"supportsRtl" => {
                out.fact(SPECIFIES_RTL, e, a.name_start, b"", b"", b"", 0);
                if f.name(e) != b"application" {
                    out.report_attr(
                        &RTL_ENABLED,
                        e,
                        a,
                        format!("Wrong declaration: `{}` should be defined on the `<application>` element", String::from_utf8_lossy(f.attr_name(a))),
                    );
                }
                // `Boolean.valueOf`.
                if value.eq_ignore_ascii_case(b"true") && below_17 {
                    out.fact(CANDIDATE, e, a.value_start, b"", b"", b"", K_TARGET);
                }
            }
            b"textAlignment" => {
                out.fact(USES_RTL, e, a.name_start, b"", b"", b"", 0);
                let expected: &[u8] = if value == b"center" {
                    b"center_horizontal"
                } else if value.ends_with(b"Start") {
                    b"start"
                } else if value.ends_with(b"End") {
                    b"end"
                } else {
                    // `inherit`, `gravity`, …
                    return;
                };
                match f.android(e, b"gravity").or_else(|| f.android(e, b"layout_gravity")) {
                    Some(gravity) => {
                        let spec = f.attr_value(gravity);
                        // `center` stands for both of its directions.
                        let agrees = spec.split(|&b| b == b'|').map(java_trim).any(|g| g == expected || (g == b"center" && expected == b"center_horizontal"));
                        if !agrees {
                            out.fact(CANDIDATE, e, a.value_start, spec, expected, b"", K_INCONSISTENT);
                        }
                    }
                    None => {
                        if below_17 && folder_version(f.folder()) < RTL_API {
                            out.fact(CANDIDATE, e, a.name_start, expected, b"", b"", K_ALSO_GRAVITY);
                        }
                    }
                }
            }
            b"gravity" | b"layout_gravity" => {
                let left = contains(value, b"left");
                if !left && !contains(value, b"right") {
                    if contains(value, b"start") || contains(value, b"end") {
                        out.fact(USES_RTL, e, a.name_start, b"", b"", b"", 0);
                    }
                    return;
                }
                out.fact(CANDIDATE, e, a.value_start, b"", b"", b"", K_GRAVITY | if left { F_LEFT } else { 0 });
            }
            _ => {
                let Some((twin, old)) = twin(name) else { return };
                if let Some(opposite) = opposite(name) {
                    // A padding or margin attribute.
                    match f.android(e, opposite.as_bytes()) {
                        Some(o) => {
                            if f.attr_value(o) == value {
                                // Symmetric: lint says nothing more about it.
                                return;
                            }
                        }
                        None => {
                            // The opposite side may be given in the other vocabulary.
                            let other = self::twin(opposite.as_bytes()).map(|t| t.0).unwrap_or("");
                            if name.starts_with(b"padding") && f.android(e, other.as_bytes()).is_none() {
                                out.fact(CANDIDATE, e, a.name_start, f.attr_name(a), b"", b"", K_SYMMETRY);
                            }
                        }
                    }
                }
                let has_twin = f.android(e, twin.as_bytes()).is_some();
                if old {
                    if has_twin {
                        let v17 = folder_version(f.folder()) >= RTL_API;
                        if from_17 || v17 {
                            out.fact(CANDIDATE, e, a.name_start, f.attr_name(a), b"", b"", K_REDUNDANT | if v17 { F_V17 } else { 0 });
                        }
                    } else {
                        if below_17 && folder_version(f.folder()) < RTL_API {
                            out.fact(CANDIDATE, e, a.name_start, f.attr_name(a), value, b"", K_ADD);
                        }
                        if from_17 {
                            out.fact(CANDIDATE, e, a.name_start, f.attr_name(a), value, b"", K_REPLACE);
                        }
                    }
                } else if below_17 && !has_twin && folder_version(f.folder()) < RTL_API {
                    out.fact(CANDIDATE, e, a.name_start, f.attr_name(a), value, b"", K_ALSO_OLD);
                }
            }
        }
    }

    fn elements(&self) -> &'static [&'static str] {
        &["manifest"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.kind != XmlKind::Manifest || f.root() != Some(e) {
            return;
        }
        let mut n = 0u64;
        let mut supports: &[u8] = b"";
        // `getFirstSubTagByName(root, "application")`.
        if let Some(app) = f.children(e).find(|&c| f.name(c) == b"application") {
            if let Some(v) = f.android_str(app, b"supportsRtl") {
                n |= 1;
                supports = v;
            }
        }
        // The first `<uses-sdk>` anywhere, as `getElementsByTagName` finds it.
        if let Some(sdk) = f.elems().find(|&c| f.name(c) == b"uses-sdk") {
            if let Some(target) = f.android_str(sdk, b"targetSdkVersion").and_then(|v| std::str::from_utf8(v).ok()).and_then(|v| v.parse::<u64>().ok()) {
                n |= (target + 1) << 8;
            }
        }
        out.fact(MANIFEST, u32::MAX, 0, supports, b"", b"", n);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let text = f.text(n);
        let left = text == b"LEFT";
        if !left && text != b"RIGHT" {
            return;
        }
        let Some(parent) = f.tree.parent_of(n) else { return };
        let qualifier = match f.tree.k(parent) {
            // `Gravity::LEFT` is a reference to the property, not a use of the constant.
            K::CallableRef => return,
            K::DotQualified => match qualified_parts(f, parent) {
                Some((receiver, selector)) if selector == n => Some(receiver),
                _ => None,
            },
            _ => None,
        };
        let is_gravity = match qualifier {
            Some(r) => match f.tree.k(r) {
                K::NameRef => refers_to(f, f.text(r), "android.view.Gravity"),
                K::DotQualified => f.text(r) == b"android.view.Gravity",
                _ => false,
            },
            // The constant imported by name.
            None => refers_to(f, text, if left { "android.view.Gravity.LEFT" } else { "android.view.Gravity.RIGHT" }),
        };
        if is_gravity {
            out.fact(CANDIDATE, n, f.span(n).0, b"", b"", b"", K_KOTLIN | if left { F_LEFT } else { 0 });
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `targetSdk = 35`, `targetSdkVersion(35)`, `targetSdk(35)`, in `defaultConfig { }`.
        let value = if f.tree.k(n) == K::Binary {
            if f.op_kind(n) != T::Eq {
                return;
            }
            let (Some(target), Some(value)) = (f.tree.first_child(n), f.tree.last_child(n)) else { return };
            if f.tree.k(target) != K::NameRef || f.text(target) != b"targetSdk" {
                return;
            }
            value
        } else {
            if !matches!(callee_name(f, n), Some(b"targetSdkVersion") | Some(b"targetSdk")) {
                return;
            }
            let mut args = value_args(f, n);
            let (Some(arg), None) = (args.next(), args.next()) else { return };
            let Some(value) = arg_expression(f, arg) else { return };
            value
        };
        if f.tree.k(value) != K::IntConst {
            return;
        }
        let Some(level) = f.text_str(value).parse::<u64>().ok() else { return };
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            if f.tree.k(a) == K::Call && callee_name(f, a) == Some(b"defaultConfig") {
                out.fact(GRADLE_TARGET, n, f.span(n).0, b"", b"", b"", level);
                return;
            }
            p = f.tree.parent_of(a);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let candidates = p.own(CANDIDATE);
        let uses = p.own(USES_RTL);
        if candidates.is_empty() && uses.is_empty() {
            return;
        }
        let min = p.min_sdk;

        // Each module's main manifest, and the target it or the build script gives.
        let mut modules: Vec<Module> = Vec::new();
        for m in p.own(MANIFEST) {
            let module = p.module(m.file);
            let rank = manifest_rank(p.path(m.file), if module == u32::MAX { "" } else { p.modules[module as usize].as_str() });
            match modules.iter_mut().find(|x| x.module == module) {
                Some(x) => {
                    if rank < x.rank {
                        x.rank = rank;
                        x.manifest = Some(m);
                    }
                }
                None => modules.push(Module { module, rank, manifest: Some(m), gradle_target: None }),
            }
        }
        for g in p.own(GRADLE_TARGET) {
            let module = p.module(g.file);
            match modules.iter_mut().find(|x| x.module == module) {
                Some(x) => {
                    x.gradle_target.get_or_insert(g.n as u32);
                }
                None => modules.push(Module { module, rank: u8::MAX, manifest: None, gradle_target: Some(g.n as u32) }),
            }
        }
        // What a module says its target is; lint falls back to the minSdkVersion.
        let known_target = |m: &Module| m.gradle_target.or_else(|| m.manifest.and_then(|f| ((f.n >> 8) as u32).checked_sub(1)));
        let target_of = |module: u32| -> u32 { modules.iter().find(|x| x.module == module).and_then(known_target).unwrap_or(min) };

        // The app's merged manifest, as far as lintel can tell: any manifest at all, and the
        // first `<application>` that says something about `supportsRtl`.
        let any_manifest = modules.iter().any(|m| m.manifest.is_some());
        let says_false = modules.iter().filter_map(|m| m.manifest).find(|f| f.n & 1 != 0).is_some_and(|f| p.s(f.a) == b"false");
        // The app's target: the highest one stated. In a Gradle build that states none where
        // lintel can read it (a version catalog, a convention plugin), lint has the real number
        // from the build model and lintel does not: it is then taken to be at least 17, which
        // every build of the last decade is, rather than the minSdkVersion.
        let stated = modules.iter().filter_map(known_target).max();
        let target_17 = match stated {
            Some(t) => t.max(min) >= RTL_API,
            None => !p.modules.is_empty() || min >= RTL_API,
        };
        let rtl = target_17 && any_manifest && !says_false;

        for c in candidates {
            let kind = c.n & KIND_MASK;
            let v17 = c.n & F_V17 != 0;
            let left = c.n & F_LEFT != 0;
            // The attribute as written (`android:paddingLeft`), its prefix and its own name.
            let attr = p.str(c.a);
            let (prefix, name) = attr.split_once(':').unwrap_or(("", attr));
            let value = p.str(c.b);
            let twin_name = twin(name.as_bytes()).map(|t| t.0).unwrap_or("");
            match kind {
                K_TARGET => {
                    if min < RTL_API && !target_17 {
                        out.report(&RTL_ENABLED, c, "You must set `android:targetSdkVersion` to at least 17 when enabling RTL support");
                    }
                }
                K_ALSO_GRAVITY => {
                    if rtl && min < RTL_API {
                        out.report(
                            &RTL_COMPAT,
                            c,
                            format!("To support older versions than API 17 (project specifies {min}) you must **also** specify `gravity` or `layout_gravity=\"{attr}\"`"),
                        );
                    }
                }
                K_INCONSISTENT => {
                    if rtl {
                        out.report(
                            &RTL_COMPAT,
                            c,
                            format!("Inconsistent alignment specification between `textAlignment` and `gravity` attributes: was `{attr}`, expected `{value}`"),
                        );
                    }
                }
                K_GRAVITY => {
                    if rtl {
                        let (new, old) = if left { ("start", "left") } else { ("end", "right") };
                        out.report(&RTL_HARDCODED, c, format!("Use \"`{new}`\" instead of \"`{old}`\" to ensure correct behavior in right-to-left locales"));
                    }
                }
                K_SYMMETRY => {
                    if rtl {
                        let opposite = opposite(name.as_bytes()).unwrap_or("");
                        out.report(&RTL_SYMMETRY, c, format!("When you define `{name}` you should probably also define `{opposite}` for right-to-left symmetry"));
                    }
                }
                K_REDUNDANT => {
                    if rtl && (min >= RTL_API || v17) {
                        let target = target_of(p.module(c.file));
                        out.report(&RTL_HARDCODED, c, format!("Redundant attribute `{name}`; already defining `{twin_name}` with `targetSdkVersion` {target}"));
                    }
                }
                K_ADD => {
                    // The one message that does not ask whether right-to-left applies.
                    if min < RTL_API {
                        out.report(&RTL_HARDCODED, c, format!("Consider adding `{prefix}:{twin_name}=\"{value}\"` to better support right-to-left layouts"));
                    }
                }
                K_REPLACE => {
                    if rtl && min >= RTL_API {
                        out.report(
                            &RTL_HARDCODED,
                            c,
                            format!("Consider replacing `{attr}` with `{prefix}:{twin_name}=\"{value}\"` to better support right-to-left layouts"),
                        );
                    }
                }
                K_ALSO_OLD => {
                    if rtl && min < RTL_API {
                        // `convertNewToOld` on the value too.
                        let old_value = if value.contains("Start") { value.replace("Start", "Left") } else { value.replace("End", "Right") };
                        out.report(
                            &RTL_COMPAT,
                            c,
                            format!("To support older versions than API 17 (project specifies {min}) you should **also** add `{prefix}:{twin_name}=\"{old_value}\"`"),
                        );
                    }
                }
                K_KOTLIN => {
                    if rtl {
                        let (new, old) = if left { ("START", "LEFT") } else { ("END", "RIGHT") };
                        out.report(&RTL_HARDCODED, c, format!("Use \"`Gravity.{new}`\" instead of \"`Gravity.{old}`\" to ensure correct behavior in right-to-left locales"));
                    }
                }
                _ => {}
            }
        }

        // A module that uses right-to-left attributes and nowhere says `supportsRtl`: at its
        // manifest, if it has one.
        if rtl {
            let specifies = p.own(SPECIFIES_RTL);
            let mut seen: Vec<u32> = Vec::new();
            for u in uses {
                let module = p.module(u.file);
                if seen.contains(&module) {
                    continue;
                }
                seen.push(module);
                if specifies.iter().any(|s| p.module(s.file) == module) {
                    continue;
                }
                let Some(manifest) = modules.iter().find(|x| x.module == module).and_then(|x| x.manifest) else { continue };
                out.report_file(
                    &RTL_ENABLED,
                    manifest.file,
                    "The project references RTL attributes, but does not explicitly enable or disable RTL support with `android:supportsRtl` in the manifest",
                );
            }
        }
    }
}

struct Module<'a> {
    module: u32,
    /// How good a candidate for the main manifest `manifest` is (lower is better).
    rank: u8,
    manifest: Option<&'a Fact>,
    gradle_target: Option<u32>,
}

/// Which of a module's manifests is the main one: the one of the `main` source set (or, in the
/// old project layout, the one at the top), then a multiplatform module's Android one.
fn manifest_rank(path: &str, module_dir: &str) -> u8 {
    let rel = path.strip_prefix(module_dir).unwrap_or(path).trim_start_matches('/');
    match rel {
        "src/main/AndroidManifest.xml" | "AndroidManifest.xml" => 0,
        "src/androidMain/AndroidManifest.xml" => 1,
        _ => 2,
    }
}

/// The start/end attribute of a left/right one and the other way round, and whether the name
/// given is the old (left/right) one.
fn twin(name: &[u8]) -> Option<(&'static str, bool)> {
    Some(match name {
        b"layout_alignParentLeft" => ("layout_alignParentStart", true),
        b"layout_alignParentRight" => ("layout_alignParentEnd", true),
        b"layout_marginLeft" => ("layout_marginStart", true),
        b"layout_marginRight" => ("layout_marginEnd", true),
        b"paddingLeft" => ("paddingStart", true),
        b"paddingRight" => ("paddingEnd", true),
        b"drawableLeft" => ("drawableStart", true),
        b"drawableRight" => ("drawableEnd", true),
        b"listPreferredItemPaddingLeft" => ("listPreferredItemPaddingStart", true),
        b"listPreferredItemPaddingRight" => ("listPreferredItemPaddingEnd", true),
        b"layout_toLeftOf" => ("layout_toStartOf", true),
        b"layout_toRightOf" => ("layout_toEndOf", true),
        b"layout_alignLeft" => ("layout_alignStart", true),
        b"layout_alignRight" => ("layout_alignEnd", true),
        b"layout_alignParentStart" => ("layout_alignParentLeft", false),
        b"layout_alignParentEnd" => ("layout_alignParentRight", false),
        b"layout_marginStart" => ("layout_marginLeft", false),
        b"layout_marginEnd" => ("layout_marginRight", false),
        b"paddingStart" => ("paddingLeft", false),
        b"paddingEnd" => ("paddingRight", false),
        b"drawableStart" => ("drawableLeft", false),
        b"drawableEnd" => ("drawableRight", false),
        b"listPreferredItemPaddingStart" => ("listPreferredItemPaddingLeft", false),
        b"listPreferredItemPaddingEnd" => ("listPreferredItemPaddingRight", false),
        b"layout_toStartOf" => ("layout_toLeftOf", false),
        b"layout_toEndOf" => ("layout_toRightOf", false),
        b"layout_alignStart" => ("layout_alignLeft", false),
        b"layout_alignEnd" => ("layout_alignRight", false),
        _ => return None,
    })
}

/// The opposite side of a padding or margin attribute, in the same vocabulary.
fn opposite(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"paddingLeft" => "paddingRight",
        b"paddingRight" => "paddingLeft",
        b"paddingStart" => "paddingEnd",
        b"paddingEnd" => "paddingStart",
        b"layout_marginLeft" => "layout_marginRight",
        b"layout_marginRight" => "layout_marginLeft",
        b"layout_marginStart" => "layout_marginEnd",
        b"layout_marginEnd" => "layout_marginStart",
        _ => return None,
    })
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// `String.trim()`: everything up to the space character goes.
fn java_trim(mut s: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = s {
        if *first <= b' ' {
            s = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., last] = s {
        if *last <= b' ' {
            s = rest;
        } else {
            break;
        }
    }
    s
}

/// The API level a resource folder is for (`layout-v17`, `layout-land-v21`), or 0.
fn folder_version(folder: &str) -> u32 {
    folder
        .split('-')
        .skip(1)
        .find_map(|q| q.strip_prefix('v').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse().ok()))
        .unwrap_or(0)
}
