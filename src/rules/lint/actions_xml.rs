//! lint's `ActionsXmlDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ActionsXmlDetector.kt`.
//! Issues:
//! - ValidActionsXml: Invalid Action Descriptor (xml-local, off by default)
//!
//! An `xml` resource whose root is `<actions>` is validated as the detector does, element by
//! element, stopping where it stops (its `?: return` chains). Attributes are read by their whole
//! names (`getAttribute`, `""` when absent).
//!
//! The file must also be registered in the manifest
//! (`<meta-data android:name="com.google.android.actions" android:resource="@xml/…">` under
//! `<application>`), which lint asks of the main project's merged manifest; that is decided in
//! `finish`:
//!
//! - lint's command line analyses globally: reported unless the project is a library, at the
//!   `<actions>` element, whatever else the file had; the merged manifest is the root
//!   `AndroidManifest.xml`.
//! - a Gradle build (partial analysis): reported only when nothing else was found in the file, and
//!   not for a library main project; the merged manifest is taken as the main project's and its
//!   modules' manifests together. Libraries' (AARs') manifests are not seen, and a module whose
//!   kind is unknown (a convention plugin) is not decided.

use crate::rules::prelude::*;

use super::fine_location::merged_groups;
use super::foreground_service_permission::CLI;
use super::locale_folder::locale_qualifier;

pub const IMPLEMENTED: bool = true;

pub static VALID_ACTIONS_XML: RuleMeta = RuleMeta {
    id: "ValidActionsXml",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VALID_ACTIONS_XML];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An `<actions>` file, at `getElementLocation(root)`: `a` its base name; `n` 1 when the file had a
/// problem (`foundProblem`).
const ACTIONS: u16 = 1;

/// A manifest's `<application>` (the first child of the root by that name): `a` the names of the
/// resources its `com.google.android.actions` meta-data point to, a line each; `n` 1 when it has a
/// child node (`firstChild != null`).
const APPLICATION: u16 = 2;

const ACTIONS_MANIFEST_NAME: &[u8] = b"com.google.android.actions";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Xml, XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Manifest {
            application(f, root, out);
            return;
        }
        let mut v = Validator { f, out, found: false };
        match f.name(root) {
            b"actions" => {}
            b"action" => {
                v.wrong_parent(root, "actions");
                return;
            }
            _ => return,
        }
        v.check_actions(root);
        let found = v.found;
        let file = f.path.rsplit('/').next().unwrap_or(f.path);
        let base = match file.find('.') {
            Some(i) if i > 0 => &file[..i],
            _ => file,
        };
        out.fact(ACTIONS, root, f.element_location(root), base.as_bytes(), b"", b"", found as u64);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let actions = p.own(ACTIONS);
        if actions.is_empty() {
            return;
        }
        let applications = p.own(APPLICATION);
        for fact in actions {
            let main = super::foreground_service_permission::mains(p, fact.file)[0];
            if main == CLI {
                // `context.project.isLibrary`, then the root manifest.
                if p.android_library {
                    continue;
                }
                let app = applications.iter().find(|a| p.path(a.file) == "AndroidManifest.xml");
                if missing(p, app.into_iter(), p.s(fact.a)) {
                    report(p, fact, out);
                }
            } else {
                if fact.n != 0 || p.module_info[main as usize].kind != ModuleKind::Application {
                    continue;
                }
                let groups = merged_groups(p, applications);
                let Some((_, group)) = groups.iter().find(|g| g.0 == main) else { continue };
                if missing(p, group.iter().copied(), p.s(fact.a)) {
                    report(p, fact, out);
                }
            }
        }
    }
}

fn report(p: &Project, fact: &Fact, out: &mut ProjectSink) {
    let name = p.str(fact.a);
    out.report(
        &VALID_ACTIONS_XML,
        fact,
        format!("This action resource should be registered in the manifest under the `<application>` tag as `<meta-data android:name=\"com.google.android.actions\" android:resource=\"@xml/{name}\" />`"),
    );
}

/// `isMissingFromManifest`: there is an `<application>` with something in it, and none of its
/// actions meta-data names this resource.
fn missing<'a>(p: &Project, apps: impl Iterator<Item = &'a Fact>, name: &[u8]) -> bool {
    let mut any = false;
    for app in apps {
        if p.s(app.a).split(|&b| b == b'\n').any(|n| n == name) {
            return false;
        }
        any |= app.n != 0;
    }
    any
}

/// The manifest's `<application>` (`subtag`: the first child element by that name) and its actions
/// meta-data.
fn application(f: &XmlFile, root: u32, out: &mut Sink) {
    let Some(app) = f.children(root).find(|&c| f.name(c) == b"application") else { return };
    let mut names: Vec<u8> = Vec::new();
    for m in f.children(app).filter(|&c| f.name(c) == b"meta-data") {
        let value = |local: &[u8]| f.attr_uri(m, ANDROID_URI, local).map(|a| f.value(a)).unwrap_or_default();
        if value(b"name").as_ref() == ACTIONS_MANIFEST_NAME {
            let resource = value(b"resource");
            if let Some(url) = parse_ref(&resource) {
                names.extend_from_slice(url.name);
                names.push(b'\n');
            }
        }
    }
    let el = f.elem(app);
    let has_child = el.content_end > el.open_end;
    out.fact(APPLICATION, app, el.start, &names, b"", b"", has_child as u64);
}

struct Validator<'f, 'a, 's> {
    f: &'f XmlFile<'a>,
    out: &'s mut Sink,
    found: bool,
}

impl<'f, 'a> Validator<'f, 'a, '_> {
    fn report(&mut self, e: u32, off: u32, msg: String) {
        self.found = true;
        self.out.report(&VALID_ACTIONS_XML, e, off, msg);
    }

    fn report_line_col(&mut self, e: u32, line: u32, col: u32, msg: String) {
        self.found = true;
        self.out.report_line_col(&VALID_ACTIONS_XML, e, line, col, msg);
    }

    fn tag(&self, e: u32) -> &'a str {
        self.f.name_str(e)
    }

    /// `getAttribute(name)`: by whole name, `""` when absent.
    fn attribute(&self, e: u32, name: &[u8]) -> std::borrow::Cow<'a, [u8]> {
        self.f.attr(e, name).map(|a| self.f.value(a)).unwrap_or_default()
    }

    fn check_actions(&mut self, actions: u32) {
        let f = self.f;
        for action in f.children(actions) {
            if !self.check_parent(action) {
                return;
            }
            if f.name(action) == b"action" {
                self.check_action(action);
            }
        }
        // `supportedLocales`: each comma-separated locale must be a valid BCP 47 qualifier.
        let Some(node) = f.attr(actions, b"supportedLocales") else { return };
        let locales = f.value(node);
        let locales = String::from_utf8_lossy(&locales);
        let (line, col) = f.value_line_col(node);
        let mut index = 0;
        for locale in locales.split(',') {
            let bcp = format!("b+{}", kotlin_trim(locale).replace('-', "+"));
            if locale_qualifier(&bcp, false).is_none() {
                self.report_line_col(actions, line, col + index as u32, format!("Invalid BCP-47 locale qualifier `{locale}`"));
                return;
            }
            index += java::utf16_len(locale) + 1;
        }
    }

    fn check_action(&mut self, action: u32) {
        let f = self.f;
        if !self.check_parent(action) || self.check_required(action, b"intentName", true).is_none() {
            return;
        }
        let mut fulfillment = false;
        let mut entity_set_reference = false;
        let mut parameter_names: Vec<Vec<u8>> = Vec::new();
        let mut non_required_template = false;
        for child in f.children(action) {
            let tag = f.name(child);
            if tag == b"action" {
                self.nesting_not_allowed(child);
                return;
            }
            if !self.check_parent(child) {
                return;
            }
            match tag {
                b"parameter" => {
                    if self.check_parameter(child, &mut parameter_names) {
                        entity_set_reference = true;
                    }
                }
                b"fulfillment" => {
                    self.check_fulfillment(child);
                    fulfillment = true;
                    if !self.template_requires_parameters(child) {
                        non_required_template = true;
                    }
                }
                _ => {}
            }
        }
        let at = f.element_location(action);
        if !fulfillment {
            if !entity_set_reference {
                self.report(action, at, "`<action>` must declare a `<fulfillment>` or a `<parameter>` with an `<entity-set-reference>`".into());
            }
        } else if !non_required_template {
            self.report(action, at, "At least one <fulfillment> `urlTemplate` must not be required".into());
        }
    }

    fn template_requires_parameters(&self, fulfillment: u32) -> bool {
        self.f.children(fulfillment).any(|c| self.f.name(c) == b"parameter-mapping" && self.attribute(c, b"required").as_ref() == b"true")
    }

    fn check_parameter(&mut self, parameter: u32, names: &mut Vec<Vec<u8>>) -> bool {
        let f = self.f;
        if !self.check_parent(parameter) || self.check_required(parameter, b"name", true).is_none() {
            return false;
        }
        let Some(name) = self.check_required(parameter, b"name", true) else { return false };
        self.check_not_already_present(&name, b"name", names, parameter, "action", "parameter");
        let mut has = false;
        for child in f.children(parameter) {
            let tag = f.name(child);
            if tag == b"parameter" {
                self.nesting_not_allowed(child);
                return false;
            }
            if !self.check_parent(child) {
                return false;
            }
            if tag == b"entity-set-reference" {
                self.check_required(child, b"urlFilter", true);
                has = true;
            }
        }
        has
    }

    fn check_fulfillment(&mut self, fulfillment: u32) {
        let f = self.f;
        if !self.check_parent(fulfillment) {
            return;
        }
        let Some(template) = self.check_required(fulfillment, b"urlTemplate", false) else { return };
        let template_parameters = uri_template_parameters(&template);
        let mut intent_parameters: Vec<Vec<u8>> = Vec::new();
        let mut url_parameters: Vec<Vec<u8>> = Vec::new();
        for child in f.children(fulfillment) {
            let tag = f.name(child);
            if tag == b"fulfillment" {
                self.nesting_not_allowed(child);
                return;
            }
            if !self.check_parent(child) {
                return;
            }
            if tag == b"parameter-mapping" {
                let parameter = self.check_parameter_mapping(child, &mut intent_parameters, &mut url_parameters);
                if let Some(parameter) = parameter {
                    if !template_parameters.contains(&parameter) && !parameter.starts_with(b"@") && parameter != b"url" {
                        let msg = format!("The parameter `{}` is not present in the `urlTemplate`", String::from_utf8_lossy(&parameter));
                        self.report(child, f.element_location(child), msg);
                    }
                }
            }
        }
        if template_parameters.iter().any(|t| t == b"url") && !url_parameters.iter().any(|u| u == b"url") {
            let action = f.parent(fulfillment).unwrap();
            let has = f.children(action).any(|p| f.name(p) == b"parameter" && f.children(p).any(|c| f.name(c) == b"entity-set-reference"));
            if has {
                url_parameters.push(b"url".to_vec());
            }
        }
        let missing: Vec<String> = template_parameters.iter().filter(|t| !url_parameters.contains(t)).map(|t| String::from_utf8_lossy(t).into_owned()).collect();
        if missing.is_empty() {
            return;
        }
        let message = if missing.len() == 1 {
            format!("The parameter {} is not defined as a `<parameter-mapping>` element below", missing[0])
        } else {
            format!("The parameters {} are not defined as `<parameter-mapping>` elements below", missing.join(" and "))
        };
        let attr = f.attr(fulfillment, b"urlTemplate").unwrap();
        let (line, col) = f.value_line_col(attr);
        self.report_line_col(fulfillment, line, col, message);
    }

    fn check_parameter_mapping(&mut self, mapping: u32, intent_parameters: &mut Vec<Vec<u8>>, url_parameters: &mut Vec<Vec<u8>>) -> Option<Vec<u8>> {
        let intent_parameter = self.check_required(mapping, b"intentParameter", false)?;
        if !self.check_parent(mapping) {
            return None;
        }
        let url_parameter = self.check_required(mapping, b"urlParameter", false)?;
        if !url_parameters.contains(&url_parameter) {
            url_parameters.push(url_parameter.clone());
        }
        if !self.check_not_already_present(&intent_parameter, b"intentParameter", intent_parameters, mapping, "fulfillment", "parameter-mapping") {
            return None;
        }
        Some(url_parameter)
    }

    /// `checkParent`: false when the element is not under the parent its tag needs.
    fn check_parent(&mut self, e: u32) -> bool {
        let expected = match self.f.name(e) {
            b"action" => "actions",
            b"action-display" | b"parameter" | b"fulfillment" => "action",
            b"parameter-mapping" => "fulfillment",
            b"entity-set-reference" => "parameter",
            _ => return true,
        };
        let Some(parent) = self.f.parent(e) else { return true };
        if self.f.name(parent) != expected.as_bytes() {
            self.wrong_parent(e, expected);
            return false;
        }
        true
    }

    fn wrong_parent(&mut self, e: u32, expected: &str) {
        let msg = format!("`<{}>` must be inside `<{expected}>`", self.tag(e));
        self.report(e, self.f.elem(e).name_start, msg);
    }

    fn nesting_not_allowed(&mut self, e: u32) {
        let msg = format!("Nesting `<{}>` is not allowed", self.tag(e));
        self.report(e, self.f.elem(e).name_start, msg);
    }

    /// `checkNotAlreadyPresent`: false (and a report at the name attribute) for a name seen before.
    fn check_not_already_present(&mut self, name: &[u8], attribute: &[u8], names: &mut Vec<Vec<u8>>, e: u32, parent_tag: &str, name_tag: &str) -> bool {
        if !names.iter().any(|n| n == name) {
            names.push(name.to_vec());
            return true;
        }
        let at = self.f.attr(e, attribute).map_or(self.f.elem(e).start, |a| a.name_start);
        let msg = format!(
            "`<{parent_tag}>` contains two `<{name_tag}>` elements with the same {}, `{}`",
            String::from_utf8_lossy(attribute),
            String::from_utf8_lossy(name)
        );
        self.report(e, at, msg);
        false
    }

    /// `checkRequiredAttribute` (blank values not allowed): the value, or `None` after reporting
    /// that it is missing.
    fn check_required(&mut self, e: u32, attribute: &[u8], allow_reference: bool) -> Option<Vec<u8>> {
        let value = self.attribute(e, attribute);
        if !is_blank(&value) {
            if !allow_reference && value.starts_with(b"@") {
                let a = self.f.attr(e, attribute).unwrap();
                self.report(e, a.name_start, format!("`{}` must be a value, not a reference", String::from_utf8_lossy(attribute)));
            }
            return Some(value.into_owned());
        }
        self.report(e, self.f.element_location(e), format!("Missing required attribute `{}`", String::from_utf8_lossy(attribute)));
        None
    }
}

/// `getUriTemplateParameters`: the variable names of the RFC 6570 expressions of a URL template,
/// in order of first appearance. Every `{` starts an expression that runs to the next `}`.
fn uri_template_parameters(s: &[u8]) -> Vec<Vec<u8>> {
    let mut variables: Vec<Vec<u8>> = Vec::new();
    for begin in 0..s.len() {
        if s[begin] != b'{' {
            continue;
        }
        let Some(end) = s[begin + 1..].iter().position(|&b| b == b'}').map(|i| i + begin + 1) else { continue };
        let (from, to) = (begin, end + 1);
        if from + 2 > to {
            continue;
        }
        let has_operator = matches!(s[from + 1], b'+' | b'#' | b'.' | b'/' | b';' | b'?' | b'&' | b'=' | b',' | b'!' | b'@' | b'|');
        let mut offset = from + if has_operator { 2 } else { 1 };
        while offset < to {
            let begin_spec = offset;
            let mut end_spec = begin_spec;
            let mut variable_end: Option<usize> = None;
            while end_spec < to {
                let c = s[end_spec];
                if c == b',' || c == b'}' {
                    variable_end.get_or_insert(end_spec);
                    break;
                } else if c == b':' || c == b'*' {
                    variable_end = Some(end_spec);
                }
                end_spec += 1;
            }
            if let Some(ve) = variable_end.filter(|&ve| ve > begin_spec) {
                let v = s[begin_spec..ve].to_vec();
                if !variables.contains(&v) {
                    variables.push(v);
                }
            }
            offset = end_spec + 1;
        }
    }
    variables
}

/// Kotlin's `isBlank()`.
fn is_blank(v: &[u8]) -> bool {
    String::from_utf8_lossy(v).chars().all(java::kotlin_is_whitespace)
}

/// Kotlin's `String.trim()`: `Char.isWhitespace` at both ends.
fn kotlin_trim(s: &str) -> &str {
    s.trim_matches(java::kotlin_is_whitespace)
}
