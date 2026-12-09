//! lint's `OverdrawDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/OverdrawDetector.java`.
//! Issues:
//! - Overdraw: Overdraw: Painting regions more than once (xml-cross)
//!
//! lint looks at the `android:background` of every root element, infers the theme the layout is
//! shown with, and reports the background when that theme paints one too. It gathers, as it visits
//! the manifest, then the resources, then the Kotlin sources (`LintDriver.runFileDetectors`):
//! - the manifest's themes: `<application android:theme>` and each `<activity>`'s;
//! - the drawables that are not flagged (XML drawables but tiled `<bitmap>`s);
//! - the themes that paint no background (`android:windowBackground` `@null`, transparent or one of
//!   those drawables, or a parent that is such a theme);
//! - which activity shows which layout: `tools:context` on the layout's root, and `R.layout.name`
//!   anywhere inside an `Activity` subclass; and `setTheme(R.style.name)` inside one.
//!
//! Much of that depends on the order lint meets things in (a style is blank only if its parent was
//! already known to be, a drawable is exempt only if it was visited before the layout), so every
//! piece is a fact here and `finish` replays the visit in lint's order, per module (lint's state
//! is one project's). Quirks kept: a manifest theme `@style/A.B` is compared as written while the
//! themes found blank are field names (`@style/A_B`); a framework theme in the manifest becomes
//! `@android_style/…` and never counts as blank; `tools:context=".X"` is not `$`-converted; one
//! suppressed background stops all reports that would follow it.
//!
//! Whether a Kotlin class is an `Activity` lint decides by resolving its supertypes. greenlight follows
//! a superclass through the project's own classes and recognises `android.app.Activity` by the
//! file's imports; a superclass from a library (`AppCompatActivity`, `ListActivity`) cannot be
//! resolved here. Such a class matters only when it would bring a theme to a layout it names; then
//! the layout's theme is undecided and greenlight says nothing about it (lint knows the answer).
//!
//! Not ported: `R.layout.x` written as a bare name imported from the R class (lint resolves it
//! through the generated R class); Java sources; a Gradle module whose `namespace` is not a
//! string literal in `build.gradle.kts` when a name relative to the package (`.MainActivity`)
//! matters.

use crate::rules::prelude::*;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static OVERDRAW: RuleMeta = RuleMeta {
    id: "Overdraw",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&OVERDRAW];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A drawable folder's XML file (`beforeCheckFile`): `a` = `@drawable/<name>`.
const DRAWABLE_FILE: u16 = 1;
/// A tiled `<bitmap>` (`scanBitmap`): `a` = `@drawable/<file name>`.
const TILED: u16 = 2;
/// A root element's `android:background`, before the drawables check: `a` = the background,
/// `b` = `tools:context`, `c` = `SdkUtils.getLayoutName(file)`.
const ROOT_BG: u16 = 3;
/// A `<style>`: `a` = `@style/<field name>`, `b` = the parent as lint compares it, `c` = the
/// trimmed text nodes of its `android:windowBackground` item, `\0`-separated; `n` = 1 if it has
/// that item.
const STYLE: u16 = 4;
/// `<activity>` with a theme: `a` = `android:name`, `b` = the theme as a field name.
const ACTIVITY: u16 = 5;
/// `<application android:theme>`: `a` = the theme.
const APPLICATION: u16 = 6;
/// A manifest's `package`: `a`.
const PACKAGE: u16 = 7;
/// A `build.gradle.kts`: `n` = 0 if it sets no `namespace`, 1 if a string literal (`a`), 2 if
/// something else.
const NAMESPACE: u16 = 8;
/// A Kotlin class that may extend a class: `a` = its qualified name, `b` = its possible
/// superclasses (see `superclass_entries`), `n` = where it ends.
const KCLASS: u16 = 9;
/// `R.layout.<a>` in Kotlin.
const KLAYOUT: u16 = 10;
/// `setTheme(R.style.<name>)` in Kotlin: `a` = `@style/<name>`.
const KTHEME: u16 = 11;

const ACTIVITY_FQN: &str = "android.app.Activity";

pub struct Check {
    /// lint's `project.getTargetSdk()`, else `getMinSdk()`, from the run's configuration.
    api_level: Option<u32>,
}

impl Default for Check {
    fn default() -> Check {
        Check { api_level: None }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.api_level = cfg.target_sdk();
    }

    // `LayoutDetector.appliesTo` (layouts), values and drawables; and the manifest (its scope).
    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Values, XmlKind::Drawable, XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        match f.kind {
            XmlKind::Drawable => {
                let mut name = b"@drawable/".to_vec();
                name.extend_from_slice(file_resource(f.path).as_bytes());
                out.fact(DRAWABLE_FILE, u32::MAX, 0, &name, b"", b"", 0);
            }
            XmlKind::Manifest => {
                if let Some(pkg) = f.root().and_then(|r| f.value_of(r, b"package")) {
                    out.fact(PACKAGE, u32::MAX, 0, &pkg, b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn elements(&self) -> &'static [&'static str] {
        &["style", "activity", "application", "bitmap"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let android = |local: &[u8]| f.attr_uri(e, ANDROID_URI, local).map(|a| f.value(a));
        let at = f.elem(e).start;
        match f.name(e) {
            b"style" => style(f, e, out),
            b"activity" => {
                let theme = android(b"theme").unwrap_or_default();
                if !theme.is_empty() {
                    let name = android(b"name").unwrap_or_default();
                    out.fact(ACTIVITY, e, at, &name, &field_name(&theme), b"", 0);
                }
            }
            b"application" => {
                if let Some(theme) = android(b"theme") {
                    out.fact(APPLICATION, e, at, &theme, b"", b"", 0);
                }
            }
            b"bitmap" => {
                let mode = android(b"tileMode").unwrap_or_default();
                if !(&*mode == b"disabled" || mode.is_empty()) {
                    let mut name = b"@drawable/".to_vec();
                    name.extend_from_slice(file_resource(f.path).as_bytes());
                    out.fact(TILED, e, at, &name, b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["background"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // The android View attribute (not `tools:background`), on the root element only.
        if f.root() != Some(e) || f.dom_local_name(a).is_none() || f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        let background = f.value(a);
        if &*background == b"@android:color/transparent" || &*background == b"@null" || background.starts_with(b"@android:drawable/") {
            return;
        }
        // "Canonical list_item layout name".
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        if file_name.contains("list_") || file_name.contains("_item") {
            return;
        }
        let context = f.tools_attr(e, b"context").map(|c| f.value(c)).unwrap_or_default();
        let layout = file_name.split('.').next().unwrap_or(file_name);
        out.fact(ROOT_BG, e, a.name_start, &background, &context, layout.as_bytes(), 0);
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        layout_references(f, out);
        let tree = f.tree;
        let mut entries: Vec<u8> = Vec::new();
        for n in 0..tree.len() {
            match tree.k(n) {
                K::Call => set_theme(f, n, out),
                K::Class | K::ObjectDeclaration => {
                    let Some(fqn) = qualified_name(f, n) else { continue };
                    entries.clear();
                    if superclass_entries(f, n, &mut entries) {
                        out.fact(KCLASS, n, f.span(n).0, &fqn, &entries, b"", f.span(n).1 as u64);
                    }
                }
                _ => {}
            }
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !(f.path == "build.gradle.kts" || f.path.ends_with("/build.gradle.kts")) {
            return;
        }
        match namespace(f, n) {
            Some(Some(ns)) => out.fact(NAMESPACE, u32::MAX, 0, ns, b"", b"", 1),
            Some(None) => out.fact(NAMESPACE, u32::MAX, 0, b"", b"", b"", 2),
            None => out.fact(NAMESPACE, u32::MAX, 0, b"", b"", b"", 0),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let backgrounds = p.own(ROOT_BG);
        if backgrounds.is_empty() {
            return;
        }
        let mut modules: Vec<u32> = backgrounds.iter().map(|f| p.module(f.file)).collect();
        modules.dedup();
        modules.sort_unstable();
        modules.dedup();
        let classes = Classes::new(p);
        for module in modules {
            self.finish_module(p, out, module, &classes);
        }
    }
}

impl Check {
    fn finish_module<'p>(&self, p: &'p Project<'_>, out: &mut ProjectSink, module: u32, classes: &Classes<'p>) {
        let in_module = |f: &&Fact| p.module(f.file) == module;
        // `getPackage()`: the Gradle module's namespace, else the manifest's package.
        let mut package: Option<&str> = None;
        let mut package_known = true;
        match p.own(NAMESPACE).iter().find(in_module).map(|ns| ns.n) {
            Some(1) => package = p.own(NAMESPACE).iter().find(in_module).map(|ns| p.str(ns.a)),
            Some(2) => package_known = false,
            _ => package = p.own_lint_order(PACKAGE).into_iter().find(in_module).map(|m| p.str(m.a)),
        }
        let qualify = |name: &str| -> Option<String> {
            match name.strip_prefix('.') {
                Some(_) if !package_known => None,
                // `getPackage() + activity`: Java prints a missing package as `null`.
                Some(_) => Some(format!("{}{name}", package.unwrap_or("null"))),
                None => Some(name.to_string()),
            }
        };

        // The visit, in lint's order: the manifest, then the resources, then the sources.
        let mut facts: Vec<&Fact> = Vec::new();
        for tag in [DRAWABLE_FILE, TILED, ROOT_BG, STYLE, ACTIVITY, APPLICATION] {
            facts.extend(p.own(tag).iter().filter(in_module));
        }
        let phase = |f: &Fact| if p.path(f.file).ends_with("AndroidManifest.xml") { 0 } else { 1 };
        facts.sort_by_key(|f| (phase(f), p.lint_rank(f.file), f.off));

        let mut valid: HashMap<&[u8], u32> = HashMap::new();
        let mut blank: HashSet<String> = HashSet::new();
        let mut manifest_theme: Option<&str> = None;
        let mut themes: HashMap<String, Vec<Option<String>>> = HashMap::new();
        let mut layouts: HashMap<&str, Vec<(String, bool)>> = HashMap::new();
        let mut roots: Vec<&Fact> = Vec::new();
        let mut undecidable = false;
        for fact in facts {
            match fact.tag {
                DRAWABLE_FILE => *valid.entry(p.s(fact.a)).or_insert(0) += 1,
                TILED => {
                    // `ArrayList.remove`: one occurrence, if there is one.
                    if let Some(c) = valid.get_mut(p.s(fact.a)) {
                        *c = c.saturating_sub(1);
                    }
                }
                ROOT_BG => {
                    // If the drawable is a non-repeated pattern the overdraw might be intentional.
                    if valid.get(p.s(fact.a)).is_some_and(|&c| c > 0) {
                        continue;
                    }
                    roots.push(fact);
                    let context = p.str(fact.b);
                    if !context.is_empty() {
                        match qualify(context) {
                            Some(activity) => layouts.entry(p.str(fact.c)).or_default().push((activity, true)),
                            None => undecidable = true,
                        }
                    }
                }
                STYLE => {
                    let resource = p.str(fact.a);
                    let is_blank = if fact.n == 1 {
                        p.s(fact.c).split(|&b| b == 0).any(|v| {
                            !v.is_empty() && (v == b"@null" || v == b"@android:color/transparent" || valid.get(v).is_some_and(|&c| c > 0))
                        })
                    } else {
                        is_blank_theme(p.str(fact.b), &blank)
                    };
                    if is_blank {
                        blank.insert(resource.to_string());
                    }
                }
                ACTIVITY => {
                    let name = p.str(fact.a).replace('$', ".");
                    // Here a missing package leaves the name as it is.
                    let name = match name.strip_prefix('.') {
                        Some(_) if !package_known => {
                            undecidable = true;
                            continue;
                        }
                        Some(_) => match package {
                            Some(pkg) if !pkg.is_empty() => format!("{pkg}{name}"),
                            _ => name,
                        },
                        None => name,
                    };
                    themes.insert(name, vec![Some(p.str(fact.b).to_string())]);
                }
                APPLICATION => manifest_theme = Some(p.str(fact.a)),
                _ => {}
            }
        }
        if undecidable || roots.is_empty() {
            return;
        }

        // The sources: each `Activity` subclass, outer classes before the classes inside them,
        // registers the layouts it names and the theme it sets.
        let mut kt: Vec<&Fact> = Vec::new();
        for tag in [KCLASS, KLAYOUT, KTHEME] {
            kt.extend(p.own(tag).iter().filter(in_module).filter(|f| !p.in_test_sources(f.file)));
        }
        kt.sort_by_key(|f| (p.lint_rank(f.file), f.off, f.tag != KCLASS));
        for (i, class) in kt.iter().enumerate() {
            if class.tag != KCLASS {
                continue;
            }
            let certain = match classes.status(p.str(class.a)) {
                Status::Yes => true,
                Status::Unknown => false,
                Status::No => continue,
            };
            let name = p.str(class.a);
            let mut last_theme: Option<&str> = None;
            for inner in &kt[i + 1..] {
                if inner.file != class.file || inner.off as u64 >= class.n {
                    break;
                }
                match inner.tag {
                    KLAYOUT => layouts.entry(p.str(inner.a)).or_default().push((name.to_string(), certain)),
                    KTHEME => last_theme = Some(p.str(inner.a)),
                    _ => {}
                }
            }
            if let Some(theme) = last_theme {
                let set = themes.entry(name.to_string()).or_default();
                if certain {
                    set.clear();
                } else if set.is_empty() {
                    // Not an activity after all: no theme.
                    set.push(None);
                }
                set.push(Some(theme.to_string()));
            }
        }

        let fallback = match manifest_theme {
            Some(t) => t,
            None => {
                let level = p.module_info(roots[0].file).and_then(|m| m.target_sdk.or(m.min_sdk)).or(self.api_level).unwrap_or(1);
                if level >= 11 {
                    "@android:style/Theme.Holo"
                } else {
                    "@android:style/Theme"
                }
            }
        };
        for fact in roots {
            if out.suppressed_at(&OVERDRAW, fact) {
                // lint returns here: no report follows a suppressed one.
                return;
            }
            let path = p.path(fact.file);
            let file_name = path.rsplit('/').next().unwrap_or(path);
            let layout = strip_xml(file_name);
            let candidates = theme_outcomes(layouts.get(layout).map(|v| v.as_slice()).unwrap_or(&[]), &themes);
            let mut decided: Option<Option<&str>> = None;
            let mut same = true;
            for theme in &candidates {
                let theme = theme.as_deref().unwrap_or(fallback);
                let report = if is_blank_theme(theme, &blank) { None } else { Some(theme) };
                match decided {
                    None => decided = Some(report),
                    Some(r) if r == report => {}
                    Some(_) => same = false,
                }
            }
            if !same {
                continue;
            }
            if let Some(Some(theme)) = decided {
                out.report(
                    &OVERDRAW,
                    fact,
                    format!(
                        "Possible overdraw: Root element paints background `{}` with a theme that also paints a background (inferred theme is `{theme}`)",
                        p.str(fact.a)
                    ),
                );
            }
        }
    }
}

/// `isBlankTheme`.
fn is_blank_theme(name: &str, blank: &HashSet<String>) -> bool {
    if name.starts_with("@android:style/Theme_") {
        const BLANK: &[&str] = &[
            "NoFrame",
            "Theme_Wallpaper",
            "Theme_Holo_Wallpaper",
            "Theme_Translucent",
            "Theme_Dialog_NoFrame",
            "Theme_Holo_Dialog_Alert",
            "Theme_Holo_Light_Dialog_Alert",
            "Theme_Dialog_Alert",
            "Theme_Panel",
            "Theme_Light_Panel",
            "Theme_Holo_Panel",
            "Theme_Holo_Light_Panel",
        ];
        if BLANK.iter().any(|b| name.contains(b)) {
            return true;
        }
    }
    blank.contains(name)
}

/// The themes `getTheme` may find for a layout through its activities, in order: the first
/// activity with a theme decides (`None`: none has one). An activity found by a class that may not
/// be an `Activity`, or whose theme may come from such a class, makes more than one outcome.
fn theme_outcomes(activities: &[(String, bool)], themes: &HashMap<String, Vec<Option<String>>>) -> Vec<Option<String>> {
    // From the end: what the list from `i` on can give.
    let mut rest: Vec<Option<String>> = vec![None];
    for (activity, certain) in activities.iter().rev() {
        let mut here: Vec<Option<String>> = Vec::new();
        let push = |t: Option<String>, here: &mut Vec<Option<String>>| {
            if !here.contains(&t) {
                here.push(t);
            }
        };
        if !certain {
            for t in &rest {
                push(t.clone(), &mut here);
            }
        }
        match themes.get(activity) {
            None => {
                for t in &rest {
                    push(t.clone(), &mut here);
                }
            }
            Some(set) => {
                for theme in set {
                    match theme {
                        Some(t) => push(Some(t.clone()), &mut here),
                        None => {
                            for t in &rest {
                                push(t.clone(), &mut here);
                            }
                        }
                    }
                }
            }
        }
        rest = here;
    }
    rest
}

/// `scanTheme`: a style's name, its parent as `isBlankTheme` gets it, and its window background.
fn style(f: &XmlFile, e: u32, out: &mut Sink) {
    let name = f.value_of(e, b"name").unwrap_or_default();
    let mut parent: Vec<u8> = f.value_of(e, b"parent").unwrap_or_default().into_owned();
    if parent.is_empty() {
        if let Some(i) = name.iter().rposition(|&b| b == b'.') {
            parent = name[..i].to_vec();
        }
    }
    for b in parent.iter_mut() {
        if *b == b'.' {
            *b = b'_';
        }
    }
    let mut resource = b"@style/".to_vec();
    resource.extend_from_slice(&field_name(&name));
    // The first child element named `android:windowBackground`: its text nodes, trimmed.
    let item = f.children(e).find(|&c| f.value_of(c, b"name").is_some_and(|n| &*n == b"android:windowBackground"));
    let mut values: Vec<u8> = Vec::new();
    if let Some(item) = item {
        for node in f.text_nodes(item) {
            if node.cdata {
                continue;
            }
            let v = f.node_value(&node);
            let t = java_trim(&v);
            if !t.is_empty() {
                if !values.is_empty() {
                    values.push(0);
                }
                values.extend_from_slice(t);
            }
        }
    }
    out.fact(STYLE, e, f.elem(e).start, &resource, &parent, &values, item.is_some() as u64);
}

/// `getDrawableResource`'s name: the file name without `.xml`.
fn file_resource(path: &str) -> &str {
    strip_xml(path.rsplit('/').next().unwrap_or(path))
}

fn strip_xml(name: &str) -> &str {
    let n = name.len();
    if n >= 4 && name.is_char_boundary(n - 4) && name[n - 4..].eq_ignore_ascii_case(".xml") {
        &name[..n - 4]
    } else {
        name
    }
}

// --- Kotlin -------------------------------------------------------------------------------------

/// `R.layout.<name>` (with any qualifier of plain names before `R`): `ResourceReference.get` of a
/// simple name whose qualified parent is such a path.
fn layout_references(f: &KtFile, out: &mut Sink) {
    let toks = f.toks();
    for i in 4..toks.len() {
        let t = toks[i];
        if t.kind != T::Ident
            || toks[i - 1].kind != T::Dot
            || toks[i - 2].kind != T::Ident
            || toks[i - 2].text(f.src) != b"layout"
            || toks[i - 3].kind != T::Dot
            || toks[i - 4].kind != T::Ident
            || toks[i - 4].text(f.src) != b"R"
        {
            continue;
        }
        // `asQualifiedPath`: every part before `R` a plain name too.
        let mut j = i - 4;
        while j >= 2 && toks[j - 1].kind == T::Dot && toks[j - 2].kind == T::Ident {
            j -= 2;
        }
        if j >= 1 && matches!(toks[j - 1].kind, T::Dot | T::SafeAccess) {
            continue;
        }
        out.fact(KLAYOUT, u32::MAX, toks[j].start, t.text(f.src), b"", b"", 0);
    }
}

/// `setTheme(R.style.<name>)`: a call named `setTheme` with one argument that is such a path.
fn set_theme(f: &KtFile, call: u32, out: &mut Sink) {
    if callee_name(f, call) != Some(b"setTheme") {
        return;
    }
    let lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
    let mut args = value_args(f, call);
    let (Some(arg), None) = (args.next(), args.next()) else { return };
    if lambdas != 0 {
        return;
    }
    let Some(expr) = arg_expression(f, arg) else { return };
    // Plain names joined by dots, ending `R.style.<name>`.
    let r = f.tok_range(expr);
    let n = r.end - r.start;
    if n < 5 || n % 2 == 0 {
        return;
    }
    for (k, ti) in r.clone().enumerate() {
        let want = if k % 2 == 0 { T::Ident } else { T::Dot };
        if f.tok(ti).kind != want {
            return;
        }
    }
    if f.tok(r.end - 5).text(f.src) != b"R" || f.tok(r.end - 3).text(f.src) != b"style" {
        return;
    }
    let mut style = b"@style/".to_vec();
    style.extend_from_slice(f.tok(r.end - 1).text(f.src));
    out.fact(KTHEME, call, f.span(call).0, &style, b"", b"", 0);
}

/// A class's or object's qualified name; `None` for a local or anonymous one (lint's
/// `getQualifiedName()` is null for them).
fn qualified_name(f: &KtFile, c: u32) -> Option<Vec<u8>> {
    let tree = f.tree;
    let name = f.name(c)?;
    let mut outer: Vec<u32> = Vec::new();
    let mut p = tree.parent_of(c);
    while let Some(a) = p {
        match tree.k(a) {
            K::Class | K::ObjectDeclaration => outer.push(a),
            K::ClassBody | K::File => {}
            _ => return None,
        }
        p = tree.parent_of(a);
    }
    let mut fq = package_name(f).to_vec();
    for &o in outer.iter().rev() {
        if !fq.is_empty() {
            fq.push(b'.');
        }
        fq.extend_from_slice(f.name(o).unwrap_or(b"Companion"));
    }
    if !fq.is_empty() {
        fq.push(b'.');
    }
    fq.extend_from_slice(name);
    Some(fq)
}

/// The supertypes of a class that may be its superclass, each as the qualified names it may stand
/// for (` `-separated, in Kotlin's order of scopes: enclosing classes, an explicit import, the
/// package, star imports), then `!A` if it is `android.app.Activity` when none of those is a project
/// class, else `!U`; entries are `;`-separated. False if there is none: the class extends `Any`.
///
/// A supertype with a constructor call is the superclass. One without is an interface, unless the
/// class has no primary constructor and has secondary ones (which then call the superclass's).
fn superclass_entries(f: &KtFile, c: u32, out: &mut Vec<u8>) -> bool {
    let tree = f.tree;
    if is_interface(f, c) {
        return false;
    }
    let Some(list) = tree.child(c, K::SuperTypeList) else { return false };
    let plain_may_be_class = tree.k(c) == K::Class
        && tree.child(c, K::PrimaryConstructor).is_none()
        && tree.child(c, K::ClassBody).is_some_and(|b| tree.children(b).any(|m| tree.k(m) == K::SecondaryConstructor));
    let mut outers: Vec<Vec<u8>> = Vec::new();
    let mut p = tree.parent_of(c);
    while let Some(a) = p {
        if matches!(tree.k(a), K::Class | K::ObjectDeclaration) {
            if let Some(q) = qualified_name(f, a) {
                outers.push(q);
            }
        }
        p = tree.parent_of(a);
    }
    let pkg = package_name(f);
    let mut any = false;
    for entry in tree.children(list) {
        match tree.k(entry) {
            K::SuperTypeCallEntry => {}
            K::SuperTypeEntry if plain_may_be_class => {}
            _ => continue,
        }
        let Some(ty) = tree.descendants(entry).find(|&d| tree.k(d) == K::UserType) else { continue };
        // The dotted name, without type arguments.
        let mut text: Vec<u8> = Vec::new();
        for ti in f.tok_range(ty) {
            let tk = f.tok(ti);
            match tk.kind {
                T::Ident => text.extend_from_slice(tk.text(f.src)),
                T::Dot => text.push(b'.'),
                _ => break,
            }
        }
        if text.is_empty() {
            continue;
        }
        if any {
            out.push(b';');
        }
        any = true;
        let push = |out: &mut Vec<u8>, parts: &[&[u8]]| {
            for p in parts {
                out.extend_from_slice(p);
            }
            out.push(b' ');
        };
        for o in &outers {
            push(out, &[o, b".", &text]);
        }
        let activity = match text.iter().position(|&b| b == b'.') {
            None => {
                if let Some(fq) = imported(f, &text) {
                    push(out, &[fq]);
                    fq == ACTIVITY_FQN.as_bytes()
                } else {
                    if pkg.is_empty() {
                        push(out, &[&text]);
                    } else {
                        push(out, &[pkg, b".", &text]);
                    }
                    for i in imports(f).filter(|i| i.star) {
                        push(out, &[i.path, b".", &text]);
                    }
                    refers_to_type(f, &text, ACTIVITY_FQN)
                }
            }
            Some(dot) => {
                let first = &text[..dot];
                let mut expanded: Option<Vec<u8>> = None;
                if let Some(fq) = imported(f, first) {
                    let mut e = fq.to_vec();
                    e.extend_from_slice(&text[dot..]);
                    push(out, &[&e]);
                    expanded = Some(e);
                }
                if !pkg.is_empty() {
                    push(out, &[pkg, b".", &text]);
                }
                push(out, &[&text]);
                expanded.as_deref() == Some(ACTIVITY_FQN.as_bytes()) || text == ACTIVITY_FQN.as_bytes()
            }
        };
        out.extend_from_slice(if activity { b"!A" } else { b"!U" });
    }
    any
}

/// `android { namespace = … }` in a build script: `None` if there is none, `Some(None)` if it is
/// not a plain string.
fn namespace<'a>(f: &KtFile<'a>, file: u32) -> Option<Option<&'a [u8]>> {
    let tree = f.tree;
    for n in tree.descendants(file) {
        if tree.k(n) != K::Binary || f.op_text(n) != b"=" {
            continue;
        }
        let (Some(target), Some(value)) = (tree.first_child(n), tree.last_child(n)) else { continue };
        if tree.k(target) != K::NameRef || f.text(target) != b"namespace" {
            continue;
        }
        let inside_android = std::iter::successors(tree.parent_of(n), |&a| tree.parent_of(a)).any(|a| tree.k(a) == K::Call && callee_name(f, a) == Some(b"android"));
        if !inside_android {
            continue;
        }
        if tree.k(value) != K::StringTemplate {
            return Some(None);
        }
        let text = f.text(value);
        let inner = text.strip_prefix(b"\"").and_then(|t| t.strip_suffix(b"\""));
        return Some(inner.filter(|i| !i.iter().any(|&b| b == b'$' || b == b'\\' || b == b'"')));
    }
    None
}

// --- which classes are activities ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Yes,
    No,
    Unknown,
}

struct Classes<'p> {
    /// Every class the project declares.
    declared: HashSet<&'p [u8]>,
    /// Those that may extend a class: their possible superclasses.
    supers: HashMap<&'p [u8], &'p [u8]>,
    memo: std::cell::RefCell<HashMap<&'p [u8], Option<Status>>>,
}

impl<'p> Classes<'p> {
    fn new(p: &'p Project<'_>) -> Classes<'p> {
        let declared = p.core(core::CLASS).iter().map(|c| p.s(c.a)).collect();
        let supers = p.own(KCLASS).iter().map(|c| (p.s(c.a), p.s(c.b))).collect();
        Classes { declared, supers, memo: Default::default() }
    }

    fn status(&self, fqn: &str) -> Status {
        self.status_of(fqn.as_bytes())
    }

    fn status_of(&self, fqn: &[u8]) -> Status {
        if let Some(s) = self.memo.borrow().get(fqn) {
            // `None`: being computed (a cycle), which extends nothing.
            return s.unwrap_or(Status::No);
        }
        let Some((&key, &entries)) = self.supers.get_key_value(fqn) else {
            return Status::No;
        };
        self.memo.borrow_mut().insert(key, None);
        let mut result = Status::No;
        for entry in entries.split(|&b| b == b';') {
            let s = self.entry_status(entry);
            if s == Status::Yes {
                result = Status::Yes;
                break;
            }
            if s == Status::Unknown {
                result = Status::Unknown;
            }
        }
        self.memo.borrow_mut().insert(key, Some(result));
        result
    }

    fn entry_status(&self, entry: &[u8]) -> Status {
        let mut parts = entry.split(|&b| b == b' ').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                // The terminal: none of the names is a project class.
                return if part == b"!A" { Status::Yes } else { Status::Unknown };
            }
            if self.declared.contains(part) {
                return self.status_of(part);
            }
        }
        Status::Unknown
    }
}
