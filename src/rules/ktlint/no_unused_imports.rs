//! `standard:no-unused-imports` (`NoUnusedImportsRule`), run only when `.editorconfig` enables it
//! (`Rule.OnlyWhenEnabledInEditorconfig`). It compares names, resolving nothing:
//!
//! - the references are the identifiers of every reference expression outside the import
//!   directives (the package directive's included), of every operation that is an identifier
//!   (an infix call), and the first and last dot-separated parts of every doc comment link
//!   (`[name]`, and a tag's subject); backticks are removed;
//! - an import whose path is the same as an earlier one's is reported where it is;
//! - a call qualified by a class (`Outer.member(…)`, the text before its last `(` starting with
//!   an upper-case letter) whose text ends an import's path, while another import starts the
//!   same way, makes the imports ending in it unused unless some reference that is not a `.`'s
//!   selector ends their path too;
//! - an import is unused when no reference has its name (the alias, else the last segment),
//!   unless it imports from the file's own package without an alias, its name is an operator's
//!   or `componentN`, or it ends in `.provideDelegate` and the file delegates with `by`.

use super::imports::import_path;
use crate::kotlin::kdoc;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `OPERATOR_SET`.
const OPERATORS: &[&str] = &[
    "unaryPlus", "unaryMinus", "not", "inc", "dec", "plus", "minus", "times", "div", "rem", "mod", "rangeTo", "rangeUntil", "contains", "get", "set", "invoke",
    "assign", "plusAssign", "minusAssign", "timesAssign", "divAssign", "modAssign", "equals", "compareTo", "iterator", "getValue", "setValue",
];

/// `removeBackticksAndTrim`.
fn clean(s: &str) -> String {
    s.replace('`', "").trim().to_string()
}

/// `COMPONENT_N_REGEX`: `^component\d+$`.
fn is_component_n(s: &str) -> bool {
    s.strip_prefix("component").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether the second child of a `.` expression (its selector) is `n`.
fn is_selector(f: &KtFile, dq: u32, n: u32) -> bool {
    f.tree.k(dq) == K::DotQualified && f.tree.children(dq).nth(1) == Some(n)
}

/// `isParentDotQualifiedExpressionOrNull`: the reference, or the call it is the callee of, is
/// the selector of a `.` expression.
fn in_dot(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return false };
    let target = if f.tree.k(p) == K::Call { p } else { n };
    f.tree.parent_of(target).is_some_and(|dq| is_selector(f, dq, target))
}

struct Import {
    node: u32,
    /// `removeBackticksAndTrim(importPath.pathStr)`.
    path: String,
    /// `importedName` without backticks; `None` for a star import.
    name: Option<String>,
    alias: bool,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-unused-imports")
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let repeated = repeated_imports(f);
        for node in unused_import_nodes(f) {
            out.ktlint(f.span(node).0, "Unused import");
            // ktlint emits a repeated import while visiting it, the others after visiting the file.
            out.sig_visiting(if repeated.contains(&node) { node } else { 0 });
        }
    }
}

/// The imports whose path an earlier import has already.
fn repeated_imports(f: &KtFile) -> Vec<u32> {
    let mut repeated = Vec::new();
    let tree = f.tree;
    let Some(list) = tree.child(0, K::ImportList) else { return repeated };
    let mut keys: Vec<(Vec<String>, bool, Option<String>)> = Vec::new();
    for n in tree.descendants(list) {
        if tree.k(n) != K::ImportDirective {
            continue;
        }
        let Some(ip) = import_path(f, n) else { continue };
        let key = (ip.segments, ip.all_under, ip.alias);
        if keys.contains(&key) {
            repeated.push(n);
        } else {
            keys.push(key);
        }
    }
    repeated
}

/// All `K::ImportDirective` nodes reported by `standard:no-unused-imports`.
pub(super) fn unused_import_nodes(f: &KtFile) -> Vec<u32> {
        let mut unused = Vec::new();
        let tree = f.tree;
        let Some(list) = tree.child(0, K::ImportList) else { return unused };
        let list_end = f.span(list).1;

        // The imports, by path; a repeated path is reported where it is repeated.
        let mut imports: Vec<Import> = Vec::new();
        let mut keys: Vec<(Vec<String>, bool, Option<String>)> = Vec::new();
        for n in tree.descendants(list) {
            if tree.k(n) != K::ImportDirective {
                continue;
            }
            let Some(ip) = import_path(f, n) else { continue };
            let key = (ip.segments.clone(), ip.all_under, ip.alias.clone());
            if keys.contains(&key) {
                unused.push(n);
                continue;
            }
            keys.push(key);
            let mut path = ip.segments.join(".");
            if ip.all_under {
                path.push_str(".*");
            }
            let name = if ip.all_under { None } else { Some(clean(ip.alias.as_deref().unwrap_or_else(|| ip.segments.last().map(String::as_str).unwrap_or("")))) };
            imports.push(Import { node: n, path: clean(&path), name, alias: ip.alias.is_some() });
        }
        if imports.is_empty() {
            return unused;
        }

        // The package's name, and its segments as references.
        let mut refs: Vec<(String, bool)> = vec![("*".to_string(), false)];
        let mut package = String::new();
        if let Some(p) = tree.child(0, K::PackageDirective) {
            let mut segs: Vec<String> = Vec::new();
            let mut after_kw = false;
            for t in f.tok_range(p) {
                match f.tok(t).kind {
                    T::Package => after_kw = true,
                    T::Ident if after_kw => segs.push(String::from_utf8_lossy(f.tok_text(t)).into_owned()),
                    _ => {}
                }
            }
            // `package a.b.c`: `a` is a receiver, `b` and `c` are selectors.
            for (i, s) in segs.iter().enumerate() {
                let text = clean(s);
                if !text.is_empty() {
                    refs.push((text, i > 0));
                }
            }
            package = segs.iter().map(|s| s.trim_matches('`')).collect::<Vec<_>>().join(".");
        }

        let mut parent_exprs: Vec<String> = Vec::new();
        let mut found_by = false;
        for n in 0..tree.len() {
            match tree.k(n) {
                K::NameRef => {
                    let (s, e) = f.span(n);
                    if s < list_end && e > f.span(list).0 {
                        continue;
                    }
                    let text = clean(f.text_str(n));
                    if !text.is_empty() {
                        refs.push((text, in_dot(f, n)));
                    }
                }
                K::OperationRef => {
                    let t = f.tree.tok_start[n as usize];
                    if f.tok(t).kind == T::Ident {
                        let text = clean(&String::from_utf8_lossy(f.tok_text(t)));
                        if !text.is_empty() {
                            refs.push((text, in_dot(f, n)));
                        }
                    }
                }
                K::PropertyDelegate | K::DelegatedSuperTypeEntry => found_by = true,
                K::DotQualified if f.span(n).0 >= list_end => {
                    if let Some(expr) = static_import_parent(f.text_str(n), &imports) {
                        if !parent_exprs.contains(&expr) {
                            parent_exprs.push(expr);
                        }
                    }
                }
                _ => {}
            }
        }
        // Doc comment links, wherever the comment is.
        for c in f.lexed.comments.iter().filter(|c| c.kind == CommentKind::KDoc) {
            kdoc::tokens(f.src, c.start, c.end, |toks| {
                for t in toks.iter().filter(|t| t.kind == kdoc::Kind::Link) {
                    let raw = String::from_utf8_lossy(&f.src[t.start as usize..t.end as usize]).into_owned();
                    let inner = match raw.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                        Some(i) if raw.len() >= 2 => i.to_string(),
                        _ => raw.clone(),
                    };
                    let text = clean(&inner);
                    refs.push((text.split('.').next().unwrap_or("").to_string(), false));
                    refs.push((text.rsplit('.').next().unwrap_or("").to_string(), false));
                }
            });
        }

        // Imports made unused by a call qualified by their class.
        let direct: Vec<&str> = refs.iter().filter(|(_, d)| !d).map(|(t, _)| t.as_str()).collect();
        for pe in &parent_exprs {
            let suffix = format!(".{pe}");
            for imp in &imports {
                if imp.path.ends_with(&suffix) && direct.iter().all(|r| !imp.path.ends_with(&format!(".{r}"))) {
                    unused.push(imp.node);
                }
            }
        }

        let all: std::collections::HashSet<&str> = refs.iter().map(|(t, _)| t.as_str()).collect();
        for imp in &imports {
            let p = &imp.path;
            if !imp.alias && (package.is_empty() || p.starts_with(&format!("{package}."))) {
                // `importPath.substring(packageName.length + 1).indexOf('.') == -1`: from the
                // file's own package (in a file without one, a path of one segment).
                let rest: String = p.chars().skip(package.chars().count() + 1).collect();
                if !rest.contains('.') {
                    continue;
                }
            }
            let Some(name) = &imp.name else { continue };
            if all.contains(name.as_str()) {
                continue;
            }
            if OPERATORS.contains(&name.as_str()) || is_component_n(name) || (p.ends_with(".provideDelegate") && found_by) {
                continue;
            }
            unused.push(imp.node);
        }
        unused
}

/// `isExpressionForStaticImportWithExistingParentImport`: for a `.` expression whose text has a
/// `(` after its last dot, the text before its last `(` when that starts with an upper-case
/// letter (or is empty), ends some import's path, and that import's path up to it starts more
/// than one import's path.
fn static_import_parent(text: &str, imports: &[Import]) -> Option<String> {
    let last = text.rsplit('.').next().unwrap_or(text);
    if !last.contains('(') {
        return None;
    }
    let expr = match text.rfind('(') {
        Some(i) => &text[..i],
        None => text,
    };
    if expr.chars().next().is_some_and(|c| !c.is_ascii_uppercase()) {
        return None;
    }
    let suffix = format!(".{expr}");
    for m in imports.iter().filter(|i| i.path.ends_with(&suffix)) {
        let before = match m.path.find(expr) {
            Some(i) => &m.path[..i],
            None => m.path.as_str(),
        };
        if imports.iter().filter(|i| i.path.starts_with(before)).count() > 1 {
            return Some(expr.to_string());
        }
    }
    None
}
