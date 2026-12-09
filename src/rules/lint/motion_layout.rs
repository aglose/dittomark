//! lint's `MotionLayoutDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionLayoutDetector.kt`.
//! Issues:
//! - MotionLayoutInvalidSceneFileReference: layoutDescription must specify a scene file (xml-cross)
//!
//! A `MotionLayout` in a layout or xml resource must have `app:layoutDescription` (by the res-auto
//! namespace), and it must be a reference to an `xml` resource; such a reference must name a file
//! of the project with a `<MotionScene>` element in it. lint keeps the references in a map keyed by
//! resource (one finding per resource, at the last reference visited) and the scenes in a
//! `ResourceUsageModel` (names compared as `R` fields), and reports the missing ones after the
//! whole project (`afterCheckRootProject`): greenlight notes both as facts and does the same in
//! `finish`, per project (lint's command-line layout, or a Gradle module).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE: RuleMeta = RuleMeta {
    id: "MotionLayoutInvalidSceneFileReference",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Xml]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["android.support.constraint.motion.MotionLayout", "androidx.constraintlayout.motion.widget.MotionLayout", "MotionScene"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"MotionScene" {
            // `addDeclaredResource(type of the folder, file.nameWithoutExtension)`.
            let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
            let name = file_name.rfind('.').map_or(file_name, |i| &file_name[..i]);
            let ty: &[u8] = if f.kind == XmlKind::Layout { b"layout" } else { b"xml" };
            out.fact(SCENE, e, f.elem(e).start, ty, &field_name(name.as_bytes()), b"", 0);
            return;
        }
        let Some(description) = f.attr_uri(e, AUTO_URI, b"layoutDescription") else {
            // `context.getNameLocation(element)`.
            out.report(&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE, e, f.elem(e).name_start, "The attribute: `layoutDescription` is missing");
            return;
        };
        let value = f.value(description);
        // `ResourceUsageModel.getResourceFromUrl`: a resource URL that is not the framework's.
        let (line, col) = f.value_line_col(description);
        match parse_ref(&value) {
            Some(url) if !url.is_framework() && url.ty == b"xml" => {
                // `context.getValueLocation(description)`: its line is the attribute name's.
                out.fact(REFERENCE, e, description.value_start, &field_name(url.name), b"", b"", line as u64);
            }
            _ => {
                let message = format!("`{}` is an invalid value for layoutDescription", String::from_utf8_lossy(&value));
                out.report_line_col(&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE, e, line, col, message);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let references = p.own_lint_order(REFERENCE);
        if references.is_empty() {
            return;
        }
        let scenes = p.own(SCENE);
        // The last reference lint visits to each resource of each project.
        let mut last: Vec<&Fact> = Vec::new();
        for r in references {
            let same = |l: &&Fact| p.module(l.file) == p.module(r.file) && p.s(l.a) == p.s(r.a);
            match last.iter_mut().find(|l| same(l)) {
                Some(l) => *l = r,
                None => last.push(r),
            }
        }
        for r in last {
            let name = p.s(r.a);
            if scenes.iter().any(|s| p.s(s.a) == b"xml" && p.s(s.b) == name && p.module(s.file) == p.module(r.file)) {
                continue;
            }
            if out.suppressed_at(&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE, r) {
                continue;
            }
            let message = format!("The motion scene file: @xml/{} doesn't exist", String::from_utf8_lossy(name));
            out.report_at(&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE, r.file, r.n as u32, r.col, message);
        }
    }
}

/// A `<MotionScene>`: `a` the resource type of its folder, `b` its file's name as an `R` field.
const SCENE: u16 = 1;
/// A `layoutDescription` that refers to an `xml` resource: `a` its name as an `R` field, `n` the
/// line lint reports it on.
const REFERENCE: u16 = 2;
