//! lint's `DuplicateIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DuplicateIdDetector.java`.
//! Issues:
//! - DuplicateIncludedIds: Duplicate ids across layouts combined with include tags (xml-cross)
//! - DuplicateIds: Duplicate ids within a single layout (xml-local)
//!
//! Within a file lint keeps a map from each `@+id/…` it has met to the attribute that had it, and
//! reports an `id` attribute whose value is already there. Across files it builds a graph of
//! which file includes which, and from every file that nothing includes it gathers the ids of
//! everything reachable, reporting an id that arrives twice. Here the first is done per file and
//! the ids and includes of each file are facts; the graph is built in `finish`.
//!
//! What lint does and this file therefore does too:
//! - the attribute is found by its local name: `app:id` and a bare `id` count like `android:id`;
//! - ids and `layout` values are the DOM's: references decoded (`&#64;+id/a` is `@+id/a`);
//! - an element's attributes are met in the order of their names, not as written;
//! - an `<include>`'s own id is not recorded, but is reported if it repeats a recorded one;
//! - an included layout is looked up by file name among every file that has ids or includes,
//!   whatever folder it is in, so `@layout/x` can find `menu/x.xml`;
//! - a file is visited once per walk from a root, so a layout included twice by the same layout
//!   is not a duplicate of itself;
//! - a duplicate below two roots is found from each, and reported once for each;
//! - the report is at the last `<include>` of that layout in the file.
//!
//! Not reproducible: when an include can mean several same-named files (none in the including
//! file's own folder), lint takes them in the iteration order of a `HashMap` keyed by `File`,
//! which depends on the absolute path of the checkout. greenlight takes them in lint's visiting order. The
//! order matters only if those variants in turn include a common layout.

use crate::rules::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static DUPLICATE_INCLUDED_IDS: RuleMeta = RuleMeta {
    id: "DuplicateIncludedIds",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DUPLICATE_IDS: RuleMeta = RuleMeta {
    id: "DuplicateIds",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE_INCLUDED_IDS, &DUPLICATE_IDS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An id a file defines (once per id): `a` the attribute's value, `@+id/name`.
const ID: u16 = 1;
/// `<include layout="@layout/name">`: `a` the name.
const INCLUDE: u16 = 2;

thread_local! {
    /// The ids met so far in the file being checked: the hash of the value, and the attribute
    /// (the offset of its name) and element that had it. Kept between files to keep its
    /// allocation.
    static FILE_IDS: RefCell<HashMap<u64, (u32, u32), crate::rules::IdHash>> = RefCell::new(HashMap::default());
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // `FolderTypeRelationship.isIdGeneratingFolderType`.
        &[XmlKind::Layout, XmlKind::Menu, XmlKind::Drawable, XmlKind::Xml, XmlKind::Transition, XmlKind::Navigation]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        FILE_IDS.with(|ids| {
            let mut ids = ids.borrow_mut();
            ids.clear();
            for e in f.elems() {
                let el = f.elem(e);
                if el.attr_start == el.attr_end {
                    continue;
                }
                let name = f.name(e);
                if local_name(name) == b"include" {
                    // Not in the android: namespace; the DOM's value.
                    if let Some(layout) = f.value_of(e, b"layout") {
                        if let Some(target) = layout.strip_prefix(b"@layout/") {
                            out.fact(INCLUDE, e, el.start, target, b"", b"", 0);
                        }
                    }
                }
                // Attributes whose local name (or, without a prefix, name) is `id`.
                let is_id = |a: &Attr| {
                    let n = f.attr_name(a);
                    n.ends_with(b"id") && (n.len() == 2 || n[n.len() - 3] == b':')
                };
                let mut count = 0;
                let mut first: Option<&Attr> = None;
                for a in f.attrs(e) {
                    if is_id(a) {
                        count += 1;
                        first.get_or_insert(a);
                    }
                }
                let Some(first) = first else { continue };
                if count == 1 {
                    id_attribute(f, e, first, &mut ids, out);
                } else {
                    // Several id attributes on one element: lint meets them sorted by name.
                    for a in f.attrs_lint_order(e).filter(|a| is_id(a)) {
                        id_attribute(f, e, a, &mut ids, out);
                    }
                }
            }
        });
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let includes = p.own(INCLUDE);
        if includes.is_empty() {
            return;
        }
        let ids = p.own(ID);
        // A module at a time; facts are ordered by file, not by module.
        let mut modules: Vec<u32> = includes.iter().map(|f| p.module(f.file)).collect();
        modules.sort_unstable();
        modules.dedup();
        for module in modules {
            Graph::build(p, module, ids, includes).check(p, out);
        }
    }
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().position(|&b| b == b':') {
        Some(i) => &name[i + 1..],
        None => name,
    }
}

/// `visitAttribute` in lint's first phase.
fn id_attribute(f: &XmlFile, e: u32, a: &Attr, ids: &mut HashMap<u64, (u32, u32), crate::rules::IdHash>, out: &mut Sink) {
    // The attribute is known by where its name starts.
    let attr = a.name_start;
    // The DOM's value: references decoded.
    let id = f.value(a);
    let id = &id[..];
    let owner = f.name(e);
    let parent = f.parent(e);
    let parent_is = |names: &[&[u8]]| parent.is_some_and(|p| names.contains(&f.name(p)));
    // References to other views, not definitions.
    if (owner == b"android.support.constraint.Reference" || owner == b"androidx.constraintlayout.Reference")
        && parent_is(&[b"android.support.constraint.Constraints", b"androidx.constraintlayout.Constraints"])
    {
        return;
    }
    if owner == b"tag"
        && parent_is(&[
            b"android.support.constraint.Barrier",
            b"androidx.constraintlayout.widget.Barrier",
            b"android.support.constraint.Chain",
            b"androidx.constraintlayout.Chain",
            b"android.support.constraint.helper.Layer",
            b"androidx.constraintlayout.helper.widget.Layer",
            b"android.support.constraint.Group",
            b"androidx.constraintlayout.widget.Group",
        ])
    {
        return;
    }
    // A MotionScene's `<Constraint>` names a view of the layout.
    if owner == b"Constraint" {
        return;
    }
    // The map is keyed by the value's hash; two different values with one hash take the next slot.
    let mut key = crate::rules::name_hash(id);
    loop {
        match ids.get(&key) {
            Some(&(first, first_elem)) => {
                let first_attr = f.attrs(first_elem).iter().find(|o| o.name_start == first);
                if first_attr.is_none_or(|o| f.value(o).as_ref() != id) {
                    key = key.wrapping_add(1);
                    continue;
                }
                // In a navigation graph the same id under another parent is fine, and from then
                // on it is that one later ids are compared with.
                if f.kind == XmlKind::Navigation && first != attr && f.parent(first_elem) != parent {
                    ids.insert(key, (attr, e));
                    return;
                }
                out.report_attr(&DUPLICATE_IDS, e, a, format!("Duplicate id `{}`, already defined earlier in this layout", String::from_utf8_lossy(id)));
            }
            None => {
                if id.starts_with(b"@+id/") && owner != b"include" {
                    ids.insert(key, (attr, e));
                    out.fact(ID, e, a.name_start, id, b"", b"", 0);
                }
            }
        }
        return;
    }
}

/// lint's `Layout`: a file with ids or includes.
struct Node<'a> {
    file: u32,
    /// `layout/main.xml`.
    display: &'a str,
    /// `main`.
    name: &'a str,
    /// The path of the folder the file is in.
    dir: &'a str,
    ids: HashSet<&'a [u8]>,
    /// The names it includes, as written, in order; then, once resolved, the nodes.
    wants: Vec<&'a [u8]>,
    includes: Vec<usize>,
    included: bool,
}

struct Graph<'a> {
    nodes: Vec<Node<'a>>,
    /// The module's include facts, for the place to report at.
    include_facts: Vec<&'a Fact>,
}

impl<'a> Graph<'a> {
    fn build(p: &'a Project, module: u32, ids: &'a [Fact], includes: &'a [Fact]) -> Graph<'a> {
        let mut nodes: Vec<Node<'a>> = Vec::new();
        let mut by_file: HashMap<u32, usize> = HashMap::new();
        let mut node_of = |file: u32, nodes: &mut Vec<Node<'a>>| -> usize {
            *by_file.entry(file).or_insert_with(|| {
                let path = p.path(file);
                let (dir, file_name) = match path.rfind('/') {
                    Some(i) => (&path[..i], &path[i + 1..]),
                    None => ("", path),
                };
                // The folder's own name and the file's: `layout/main.xml`.
                let display = &path[dir.rfind('/').map_or(0, |i| i + 1)..];
                let name = file_name.split('.').next().unwrap_or(file_name);
                nodes.push(Node { file, display, name, dir, ids: HashSet::new(), wants: Vec::new(), includes: Vec::new(), included: false });
                nodes.len() - 1
            })
        };
        let mut include_facts = Vec::new();
        for fact in includes {
            if p.module(fact.file) == module {
                let n = node_of(fact.file, &mut nodes);
                nodes[n].wants.push(p.s(fact.a));
                include_facts.push(fact);
            }
        }
        for fact in ids {
            if p.module(fact.file) == module {
                let n = node_of(fact.file, &mut nodes);
                nodes[n].ids.insert(p.s(fact.a));
            }
        }
        // Same-named files, in lint's visiting order (lint: in the order of a hash map of files).
        let mut order: Vec<usize> = (0..nodes.len()).collect();
        order.sort_by(|&x, &y| p.lint_rank(nodes[x].file).cmp(&p.lint_rank(nodes[y].file)));
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for &n in &order {
            by_name.entry(nodes[n].name).or_default().push(n);
        }
        for from in 0..nodes.len() {
            for w in 0..nodes[from].wants.len() {
                let Ok(name) = std::str::from_utf8(nodes[from].wants[w]) else { continue };
                // A layout with no ids and no includes of its own is not in the graph.
                let Some(targets) = by_name.get(name) else { continue };
                if targets.len() == 1 {
                    link(&mut nodes, from, targets[0]);
                    continue;
                }
                // Several: the one in the same folder, if it is in the graph.
                let dir = nodes[from].dir;
                if let Some(&t) = targets.iter().find(|&&t| nodes[t].dir == dir) {
                    link(&mut nodes, from, t);
                    continue;
                }
                // If the same folder has that file but it has no ids and includes nothing, that is
                // the one the include means, and there is nothing to learn from it.
                let candidate = format!("{dir}/{name}.xml");
                if p.files.binary_search_by(|f| f.rel.as_str().cmp(&candidate)).is_ok() {
                    continue;
                }
                // Otherwise every variant that does not contradict the orientation.
                let portrait = is_portrait(dir);
                for &t in targets {
                    if is_portrait(nodes[t].dir) == portrait {
                        link(&mut nodes, from, t);
                    }
                }
            }
        }
        Graph { nodes, include_facts }
    }

    fn check(&self, p: &Project, out: &mut ProjectSink) {
        for root in 0..self.nodes.len() {
            if !self.nodes[root].included {
                let mut seen = vec![false; self.nodes.len()];
                self.gather(root, &mut seen, p, out);
            }
        }
    }

    /// lint's `getIds`: every id defined in a layout or in what it includes, reporting those that
    /// arrive a second time. `None` stands for the layout's own set, which a layout that includes
    /// nothing returns as it is.
    fn gather(&self, layout: usize, seen: &mut [bool], p: &Project, out: &mut ProjectSink) -> Option<HashSet<&'a [u8]>> {
        seen[layout] = true;
        let node = &self.nodes[layout];
        if node.includes.is_empty() {
            return None;
        }
        let mut ids = node.ids.clone();
        // The layouts included so far, each with the ids it brought: two variants of one layout
        // defining the same id is not a duplicate.
        let mut siblings: Vec<Brought<'a>> = Vec::new();
        for &included in &node.includes {
            if seen[included] {
                continue;
            }
            let gathered = self.gather(included, seen, p, out);
            let brought = Brought { node: included, gathered };
            let name = self.nodes[included].name;
            // lint walks a hash set here; the order only orders the reports.
            let mut sorted: Vec<&[u8]> = brought.ids(self).iter().copied().collect();
            sorted.sort_unstable();
            for id in sorted {
                if ids.contains(id) && !siblings.iter().any(|s| self.nodes[s.node].name == name && s.ids(self).contains(id)) {
                    self.report(layout, id, name, p, out);
                }
                ids.insert(id);
            }
            siblings.push(brought);
        }
        Some(ids)
    }

    fn report(&self, layout: usize, id: &[u8], included_name: &str, p: &Project, out: &mut ProjectSink) {
        let node = &self.nodes[layout];
        let id_text = String::from_utf8_lossy(id);
        let mut occurrences: Vec<String> = Vec::new();
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = Vec::new();
        self.find_id(layout, id, &id_text, &mut stack, &mut seen, &mut occurrences);
        // By length, then by text (Java's `String.compareTo`: UTF-16 units).
        occurrences.sort_by(|x, y| x.encode_utf16().count().cmp(&y.encode_utf16().count()).then_with(|| x.encode_utf16().cmp(y.encode_utf16())));
        let message = format!("Duplicate id {id_text}, defined or included multiple times in {}: [{}]", node.display, occurrences.join(", "));
        // lint's second pass leaves the report at the last include of that name in the file.
        let at = self.include_facts.iter().rev().find(|f| f.file == node.file && p.s(f.a) == included_name.as_bytes());
        if let Some(at) = at {
            out.report(&DUPLICATE_INCLUDED_IDS, at, message);
        }
    }

    /// lint's `findId`: where below a layout an id is defined, each with the way there.
    fn find_id(&self, layout: usize, id: &[u8], id_text: &str, stack: &mut Vec<usize>, seen: &mut [bool], occurrences: &mut Vec<String>) {
        seen[layout] = true;
        let node = &self.nodes[layout];
        if node.ids.contains(id) {
            let mut path = String::with_capacity(80);
            for &n in stack.iter() {
                path.push_str(self.nodes[n].display);
                path.push_str(" => ");
            }
            path.push_str(node.display);
            path.push_str(" defines ");
            path.push_str(id_text);
            occurrences.push(path);
        }
        if !node.includes.is_empty() {
            stack.push(layout);
            for &included in &node.includes {
                if !seen[included] {
                    self.find_id(included, id, id_text, stack, seen, occurrences);
                }
            }
            stack.pop();
        }
    }
}

/// What one included layout brought: the ids gathered below it, or, for a layout that includes
/// nothing, its own.
struct Brought<'a> {
    node: usize,
    gathered: Option<HashSet<&'a [u8]>>,
}

impl<'a> Brought<'a> {
    fn ids<'g>(&'g self, graph: &'g Graph<'a>) -> &'g HashSet<&'a [u8]> {
        self.gathered.as_ref().unwrap_or(&graph.nodes[self.node].ids)
    }
}

fn link(nodes: &mut [Node], from: usize, to: usize) {
    nodes[from].includes.push(to);
    nodes[to].included = true;
}

/// Whether a folder is for portrait: `-port`, or no orientation at all.
fn is_portrait(dir: &str) -> bool {
    let folder = &dir[dir.rfind('/').map_or(0, |i| i + 1)..];
    for qualifier in folder.split('-') {
        if qualifier == "port" {
            return true;
        } else if qualifier == "land" {
            return false;
        }
    }
    true
}
