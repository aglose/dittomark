//! lint's `MotionSceneDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionSceneDetector.kt`.
//! Issues:
//! - MotionSceneFileValidationError: Validation errors in MotionScene files (xml-local)
//!
//! The detector walks down from each `<MotionScene>` of an `xml` resource folder by tag names
//! (`tagName`, whole), through the child elements of each: constraint sets, transitions, state
//! sets. The custom attribute names it remembers are cleared at each `<Constraint>`,
//! `<KeyAttribute>`, `<KeyCycle>` and `<KeyTimeCycle>`, the only places they are read, so they are
//! a local of each of those here.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MOTION_SCENE_FILE_VALIDATION_ERROR: RuleMeta = RuleMeta {
    id: "MotionSceneFileValidationError",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_SCENE_FILE_VALIDATION_ERROR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Xml]
    }

    // lint dispatches an element by its local name (`m:MotionScene` too); the walk below compares
    // whole tag names.
    fn elements(&self) -> &'static [&'static str] {
        ALL
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name(e);
        if !tag.ends_with(b"MotionScene") || (tag.len() > 11 && tag[tag.len() - 12] != b':') {
            return;
        }
        for child in f.children(e) {
            match f.name(child) {
                b"ConstraintSet" => {
                    for c in f.children(child) {
                        if f.name(c) == b"Constraint" {
                            constraint(f, c, out);
                        }
                    }
                }
                b"Transition" => transition(f, child, out),
                b"StateSet" => {
                    for state in f.children(child).filter(|&c| f.name(c) == b"State") {
                        for variant in f.children(state).filter(|&c| f.name(c) == b"Variant") {
                            no_sub_tags(f, variant, out);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn constraint(f: &XmlFile, e: u32, out: &mut Sink) {
    let mut names: Vec<std::borrow::Cow<[u8]>> = Vec::new();
    for child in f.children(e) {
        match f.name(child) {
            b"Layout" | b"Motion" | b"PropertySet" | b"Transform" => no_sub_tags(f, child, out),
            b"CustomAttribute" => custom_attribute(f, child, &mut names, out),
            _ => {}
        }
    }
}

fn transition(f: &XmlFile, e: u32, out: &mut Sink) {
    // `checkMultipleOnClicks`: every `<OnClick>` after the first.
    for click in f.children(e).filter(|&c| f.name(c) == b"OnClick").skip(1) {
        report_name(f, click, "Can only have one `OnClick` per `Transition`", out);
    }
    for child in f.children(e) {
        match f.name(child) {
            b"KeyFrameSet" => {
                for key in f.children(child) {
                    match f.name(key) {
                        b"KeyAttribute" | b"KeyCycle" | b"KeyTimeCycle" => {
                            let mut names: Vec<std::borrow::Cow<[u8]>> = Vec::new();
                            for c in f.children(key).filter(|&c| f.name(c) == b"CustomAttribute") {
                                custom_attribute(f, c, &mut names, out);
                            }
                        }
                        b"KeyPosition" | b"KeyTrigger" => no_sub_tags(f, key, out),
                        _ => {}
                    }
                }
            }
            b"OnSwipe" | b"OnClick" => no_sub_tags(f, child, out),
            _ => {}
        }
    }
}

fn custom_attribute<'a>(f: &XmlFile<'a>, e: u32, names: &mut Vec<std::borrow::Cow<'a, [u8]>>, out: &mut Sink) {
    // `getAttributeNS(AUTO_URI, "attributeName")`: "" when absent.
    let name = f.attr_uri(e, AUTO_URI, b"attributeName").map(|a| f.value(a)).unwrap_or_default();
    if name.is_empty() {
        report_name(f, e, "`attributeName` should be defined", out);
    } else if names.contains(&name) {
        report_name(f, e, &format!("The custom attribute `{}` was specified multiple times", String::from_utf8_lossy(&name)), out);
    } else {
        names.push(name);
    }
}

/// `checkNoSubTags`: each child element is reported, at its name.
fn no_sub_tags(f: &XmlFile, e: u32, out: &mut Sink) {
    for sub in f.children(e) {
        report_name(f, sub, &format!("`{}` can not have any child tags", f.name_str(e)), out);
    }
}

fn report_name(f: &XmlFile, e: u32, msg: &str, out: &mut Sink) {
    out.report(&MOTION_SCENE_FILE_VALIDATION_ERROR, e, f.elem(e).name_start, msg);
}
