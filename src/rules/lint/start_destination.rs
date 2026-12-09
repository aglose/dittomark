//! lint's `StartDestinationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StartDestinationDetector.kt`.
//! Issues:
//! - InvalidNavigation: No start destination specified (xml-cross)
//!
//! A `<navigation>` (of a `navigation` folder; dispatched by local name) with child elements must
//! name in `app:startDestination` the id of one of them, or of the root of a graph one of its
//! `<include app:graph="…">` children includes. What the element itself says is decided where it
//! is met; a start destination that only an included graph can supply is noted as a fact and
//! decided in `finish`, from the root ids of the project's navigation files:
//!
//! - lint's command line analyses globally: the included graph is looked up in the project and
//!   its dependencies, and a graph that is not found supplies nothing.
//! - a Gradle build analyses each module on its own (partial analysis): only the module's own
//!   resources are looked in, and a graph that is not there ends the check without a finding.
//!
//! greenlight reads the included graphs from `navigation` folders: an include of another resource
//! type (`@layout/x`, which no navigation graph is) is not decided. Libraries' (AARs') graphs are
//! not seen.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_NAVIGATION: RuleMeta = RuleMeta {
    id: "InvalidNavigation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_NAVIGATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `<navigation>` whose start destination none of its own children has, but an included graph
/// may. `a`: the start destination's name; `b`: the included navigation graphs' names, a line
/// each; `c`: `startDestination`'s value; `n`: its value location (`line << 32 | col`).
const PENDING: u16 = 1;

/// A navigation file: `a` its resource name, `b` its root element's `android:id` without the
/// `@+id/` or `@id/` prefix.
const GRAPH: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Navigation]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        // `checkId`: the first start tag's `android:id` (namespace-aware), prefix stripped.
        let Some(root) = f.root() else { return };
        let id = f.attr_uri(root, ANDROID_URI, b"id").map(|a| f.value(a)).unwrap_or_default();
        let id = id.strip_prefix(b"@+id/").or_else(|| id.strip_prefix(b"@id/")).unwrap_or(&id);
        let name = resource_name(f.path.rsplit('/').next().unwrap_or(f.path));
        out.fact(GRAPH, root, f.elem(root).start, name.as_bytes(), id, b"", 0);
    }

    // lint dispatches an element by its local name.
    fn elements(&self) -> &'static [&'static str] {
        ALL
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name(e);
        if !(tag == b"navigation" || tag.ends_with(b":navigation")) {
            return;
        }
        // No children: no warning yet.
        if f.children(e).next().is_none() {
            return;
        }
        let name_at = f.elem(e).name_start;
        let attr = f.attr_uri(e, AUTO_URI, b"startDestination");
        let value = attr.map(|a| f.value(a));
        let Some(value) = value.filter(|v| !is_blank(v)) else {
            out.report(&INVALID_NAVIGATION, e, name_at, "No start destination specified");
            return;
        };
        let attr = attr.unwrap();
        let Some(url) = parse_ref(&value).filter(|u| u.ty == b"id") else {
            out.report(&INVALID_NAVIGATION, e, name_at, "`startDestination` must be an id");
            return;
        };
        let mut graphs: Vec<u8> = Vec::new();
        for child in f.children(e) {
            if f.name(child) == b"include" {
                let graph = f.attr_uri(child, AUTO_URI, b"graph").map(|a| f.value(a)).unwrap_or_default();
                let Some(included) = parse_ref(&graph) else { continue };
                if included.ty != b"navigation" {
                    // A graph greenlight does not read: not decided.
                    return;
                }
                graphs.extend_from_slice(included.name);
                graphs.push(b'\n');
            } else {
                let id = f.attr_uri(child, ANDROID_URI, b"id").map(|a| f.value(a)).unwrap_or_default();
                if parse_ref(&id).is_some_and(|c| c.name == url.name) {
                    return;
                }
            }
        }
        let message = || format!("Invalid start destination {}", String::from_utf8_lossy(&value));
        // `getValueLocation`: the value's column, on the line of the attribute's name.
        let (line, col) = f.value_line_col(attr);
        if graphs.is_empty() {
            out.report_line_col(&INVALID_NAVIGATION, e, line, col, message());
        } else {
            out.fact(PENDING, e, attr.value_start, url.name, &graphs, &value, (line as u64) << 32 | col as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let pending = p.own(PENDING);
        if pending.is_empty() {
            return;
        }
        let graphs = p.own(GRAPH);
        'facts: for fact in pending {
            let module = p.module(fact.file);
            let global = p.module_info(fact.file).is_none();
            // The resources lint looks in: the whole project on the command line, the module's
            // own in a Gradle build.
            let visible = |file: u32| global || p.module(file) == module;
            let target = p.s(fact.a);
            for name in p.s(fact.b).split(|&b| b == b'\n').filter(|n| !n.is_empty()) {
                let mut items = graphs.iter().filter(|g| p.s(g.a) == name && visible(g.file)).peekable();
                if items.peek().is_none() && !global {
                    // In another module: lint cannot check it.
                    continue 'facts;
                }
                if items.any(|g| p.s(g.b) == target) {
                    continue 'facts;
                }
            }
            if !out.suppressed_at(&INVALID_NAVIGATION, fact) {
                let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                out.report_at(&INVALID_NAVIGATION, fact.file, line, col, format!("Invalid start destination {}", p.str(fact.c)));
            }
        }
    }
}

/// Kotlin's `CharSequence.isBlank()`: every character is white space (`Char.isWhitespace`).
fn is_blank(v: &[u8]) -> bool {
    String::from_utf8_lossy(v).chars().all(java::kotlin_is_whitespace)
}
