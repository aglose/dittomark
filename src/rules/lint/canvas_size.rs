//! lint's `CanvasSizeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CanvasSizeDetector.kt`.
//! Issues:
//! - CanvasSize: Wrong Canvas Size (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java).
//!
//! In a class extending `android.view.View` or `android.graphics.drawable.Drawable`, inside its
//! methods named `onDraw` (any parameters) or `draw(Canvas)`, lint reports `canvas.getWidth()` /
//! `getHeight()` calls that resolve to `Canvas`'s methods and Kotlin property reads `x.width` /
//! `x.height` whose receiver's type is `Canvas`; everything in the method is searched (lambdas,
//! local functions, local and anonymous classes). greenlight decides the two types where the source
//! spells them out: the class's *direct* supertype is a framework view class (the list in
//! `VIEW_CLASSES`) or `Drawable`, and the receiver is a parameter or variable declared as `Canvas`
//! (also behind `!!`, `?.` or a cast to it). A class extending another class of its own or of a
//! library, a receiver whose type is inferred, and an implicit receiver (`with(canvas) { width }`)
//! are left out.
//!
//! Message: "Calling `Canvas.getWidth()` is usually wrong; you should be calling `getWidth()`
//! instead" / "Referencing `Canvas.width` …referencing `width`…"; in a `Drawable` the replacement
//! is `bounds.<name>` (Kotlin). Reported at the call or the qualified expression, receiver
//! included.

use crate::rules::lint::chrome_os_source::{call_start, expression_is, extends_one_of, report_visits, type_is_one_of};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CANVAS_SIZE: RuleMeta = RuleMeta {
    id: "CanvasSize",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CANVAS_SIZE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CANVAS: &[&str] = &["android.graphics.Canvas"];
const DRAWABLE: &[&str] = &["android.graphics.drawable.Drawable"];
/// Framework classes that are `android.view.View` or extend it.
const VIEW_CLASSES: &[&str] = &[
    "android.view.View",
    "android.view.ViewGroup",
    "android.view.SurfaceView",
    "android.view.TextureView",
    "android.widget.TextView",
    "android.widget.Button",
    "android.widget.EditText",
    "android.widget.ImageView",
    "android.widget.ImageButton",
    "android.widget.FrameLayout",
    "android.widget.LinearLayout",
    "android.widget.RelativeLayout",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::DotQualified, K::SafeQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let (calling, name, recv) = if f.tree.k(n) == K::Call {
            let Some(name) = callee_name(f, n) else { return };
            if name != b"getWidth" && name != b"getHeight" {
                return;
            }
            // `canvas.getWidth()`: no arguments, a receiver.
            if f.tree.child(n, K::ValueArgumentList).map_or(true, |l| f.tree.first_child(l).is_some()) || f.tree.child(n, K::LambdaArgument).is_some() {
                return;
            }
            let Some(p) = f.tree.parent_of(n).filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(n)) else { return };
            let Some((recv, _)) = qualified_parts(f, p) else { return };
            (true, name, recv)
        } else {
            let Some((recv, sel)) = qualified_parts(f, n) else { return };
            if f.tree.k(sel) != K::NameRef {
                return;
            }
            let name = f.text(sel);
            if name != b"width" && name != b"height" {
                return;
            }
            (false, name, recv)
        };
        if !expression_is(f, recv, n, CANVAS) {
            return;
        }
        // Every draw method of a qualifying class around the node visits it.
        let mut cur = n;
        while let Some(p) = f.tree.parent_of(cur) {
            if f.tree.k(p) == K::Fun {
                if let Some(drawable) = draw_method_class(f, p) {
                    let msg = message(calling, name, drawable);
                    let off = if calling { call_start(f, n) } else { f.span(n).0 };
                    report_visits(f, n, out, &CANVAS_SIZE, off, &msg);
                }
            }
            cur = p;
        }
    }
}

/// `Some(is_drawable)` when a function is `onDraw` or `draw(Canvas)` of a class whose direct
/// supertype is a view class or `Drawable`.
fn draw_method_class(f: &KtFile, fun: u32) -> Option<bool> {
    let name = f.name(fun)?;
    let draw = match name {
        b"onDraw" => true,
        b"draw" => {
            let mut params = value_params(f, fun);
            match (params.next(), params.next()) {
                (Some(p), None) => declared_type(f, p).is_some_and(|t| type_is_one_of(f, t, CANVAS)),
                _ => false,
            }
        }
        _ => false,
    };
    if !draw {
        return None;
    }
    let body = f.tree.parent_of(fun).filter(|&b| f.tree.k(b) == K::ClassBody)?;
    let class = f.tree.parent_of(body)?;
    if extends_one_of(f, class, DRAWABLE) {
        Some(true)
    } else if extends_one_of(f, class, VIEW_CLASSES) {
        Some(false)
    } else {
        None
    }
}

fn message(calling: bool, name: &[u8], drawable: bool) -> String {
    let name = String::from_utf8_lossy(name);
    let (verb, lower) = if calling { ("Calling", "calling") } else { ("Referencing", "referencing") };
    let parens = if calling { "()" } else { "" };
    let replacement = if drawable { format!("bounds.{name}") } else { name.to_string() };
    format!("{verb} `Canvas.{name}{parens}` is usually wrong; you should be {lower} `{replacement}{parens}` instead")
}
