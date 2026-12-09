//! lint's `ConstraintLayoutDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ConstraintLayoutDetector.kt`.
//! Issues:
//! - MissingConstraints: Missing Constraints in ConstraintLayout (xml-local)
//!
//! Each direct child of a ConstraintLayout (or of a MotionLayout without a `layoutDescription`)
//! needs a horizontal and a vertical constraint. lint decides by the *local* names of the child's
//! attributes, whatever their namespace, so a designtime `tools:layout_constraintTop_toTopOf`
//! counts as a constraint; attributes written without a namespace have no local name in lint's
//! DOM and are not looked at. Quirks kept as they are:
//! - a `Barrier` with a `…barrierDirection` attribute ends the check of the whole layout: the
//!   children after it are not looked at;
//! - a `Flow`'s `constraint_referenced_ids` is split at commas and nothing is trimmed, so in
//!   `"a, b"` the second name is `" b"`;
//! - constraints lint does not list (`layout_constraintCircle`) do not count.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MISSING_CONSTRAINTS: RuleMeta = RuleMeta {
    id: "MissingConstraints",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_CONSTRAINTS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &[
            "android.support.constraint.ConstraintLayout",
            "androidx.constraintlayout.widget.ConstraintLayout",
            "android.support.constraint.motion.MotionLayout",
            "androidx.constraintlayout.motion.widget.MotionLayout",
        ]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // A MotionLayout's scene can hold the constraints.
        if !f.elem(e).has_child_elems || f.attr_ns(e, b"app", b"layoutDescription").is_some() {
            return;
        }
        // The id lists of the layout's Flow helpers: the views named there are placed by the flow.
        let mut flows: Vec<&[u8]> = Vec::new();
        for child in f.children(e) {
            if matches!(f.name(child), b"android.support.constraint.helper.Flow" | b"androidx.constraintlayout.helper.widget.Flow") {
                for a in f.attrs(child) {
                    if local_name(f, a).is_some_and(|n| contains(n, b"constraint_referenced_ids")) {
                        flows.push(f.attr_value(a));
                    }
                }
            }
        }
        for child in f.children(e) {
            match f.name(child) {
                // Guidelines and groups need no constraints, an include may bring its own, and
                // markers are not views.
                b"android.support.constraint.Guideline"
                | b"androidx.constraintlayout.widget.Guideline"
                | b"android.support.constraint.Group"
                | b"androidx.constraintlayout.widget.Group"
                | b"include"
                | b"requestFocus"
                | b"tag"
                | b"aapt:attr"
                | b"layout"
                | b"variable"
                | b"data"
                | b"import" => continue,
                b"android.support.constraint.Barrier" | b"androidx.constraintlayout.widget.Barrier" => {
                    // lint's loop `break`s here, where `continue` was probably meant.
                    if f.attrs(child).iter().any(|a| local_name(f, a).is_some_and(|n| n.ends_with(b"barrierDirection"))) {
                        break;
                    }
                }
                _ => {}
            }
            let (mut horizontal, mut vertical) = (false, false);
            for a in f.attrs(child) {
                let Some(name) = local_name(f, a) else { continue };
                if name == b"id" && !flows.is_empty() {
                    let value = f.attr_value(a);
                    let id = value.rsplit(|&b| b == b'/').next().unwrap_or(value);
                    if flows.iter().any(|list| list.split(|&b| b == b',').any(|item| item == id)) {
                        horizontal = true;
                        vertical = true;
                        break;
                    }
                }
                if !name.starts_with(b"layout_") || name.ends_with(b"_creator") {
                    continue;
                }
                if (name == b"layout_width" && f.attr_value(a) == b"match_parent")
                    || name.ends_with(b"toLeftOf")
                    || name.ends_with(b"toRightOf")
                    || name.ends_with(b"toStartOf")
                    || name.ends_with(b"toEndOf")
                    || name.ends_with(b"toCenterX")
                {
                    horizontal = true;
                } else if (name == b"layout_height" && f.attr_value(a) == b"match_parent")
                    || name.ends_with(b"toTopOf")
                    || name.ends_with(b"toBottomOf")
                    || name.ends_with(b"toCenterY")
                    || name.ends_with(b"toBaselineOf")
                {
                    vertical = true;
                }
                if horizontal && vertical {
                    break;
                }
            }
            if horizontal && vertical {
                continue;
            }
            let message = if vertical {
                "This view is not constrained horizontally: at runtime it will jump to the left unless you add a horizontal constraint"
            } else if horizontal {
                "This view is not constrained vertically: at runtime it will jump to the top unless you add a vertical constraint"
            } else {
                "This view is not constrained. It only has designtime positions, so it will jump to (0,0) at runtime unless you add the constraints"
            };
            out.report(&MISSING_CONSTRAINTS, child, f.elem(child).name_start, message);
        }
    }
}

/// An attribute's local name as lint's DOM has it: none for an attribute without a namespace
/// (and for an `xmlns:` declaration, which has none either).
fn local_name<'a>(f: &XmlFile<'a>, a: &Attr) -> Option<&'a [u8]> {
    let prefix = f.prefix(a);
    if prefix.is_empty() || prefix == b"xmlns" {
        None
    } else {
        Some(f.local(a))
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay.windows(needle.len()).any(|w| w == needle)
}
