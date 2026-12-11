//! `standard:filename` (`FilenameRule`): a `.kt` file with a single class (and maybe extensions of
//! it) is named after the class; one with a single object or type alias after it; any other in
//! Pascal case. Reported at the start of the file. Scripts and `…package.kt` are left alone.

use super::naming_util::*;
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn pascal() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| ktlint_regex("^[A-Z][A-Za-z\\d]*$"))
}

/// The file's top-level declarations that are not private and have a name: kind and name
/// without backticks, each (kind, name) once.
fn top_level<'a>(f: &KtFile<'a>, kind: Option<K>) -> Vec<(K, &'a str)> {
    let tree = f.tree;
    let mut out: Vec<(K, &str)> = Vec::new();
    for c in tree.children(0) {
        if kind.is_some_and(|k| tree.k(c) != k) || f.has_modifier(c, Soft::Private) {
            continue;
        }
        let Some((_, name)) = identifier(f, c) else { continue };
        let name = name.strip_prefix('`').and_then(|s| s.strip_suffix('`')).unwrap_or(name);
        if !out.contains(&(tree.k(c), name)) {
            out.push((tree.k(c), name));
        }
    }
    out
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:filename")
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let path = f.path.replace('\\', "/");
        if !path.ends_with(".kt") || path.ends_with("package.kt") {
            return;
        }
        let base = path.rsplit('/').next().unwrap_or(&path);
        let name = base.split('.').next().unwrap_or(base);
        let tree = f.tree;
        let classes = top_level(f, Some(K::Class));
        if classes.len() == 1 {
            let class = classes[0].1;
            let unrelated = tree.children(0).filter(|&c| !f.has_modifier(c, Soft::Private)).any(|c| match tree.k(c) {
                K::ObjectDeclaration | K::TypeAlias | K::Property => true,
                // A function whose first type reference (its receiver, else its return type) does
                // not name the class.
                K::Fun => tree.child(c, K::TypeReference).map_or(true, |t| !f.text_str(t).contains(class)),
                _ => false,
            });
            if unrelated {
                pascal_case(name, out);
            } else if name != class {
                out.ktlint(
                    0,
                    format!(
                        "File '{name}.kt' contains a single class, and possibly related top level declarations for that class. The file should be named after the class, '{class}.kt'"
                    ),
                );
                out.sig_visiting(0);
            }
            return;
        }
        let all = top_level(f, None);
        if all.len() == 1 && matches!(all[0].0, K::ObjectDeclaration | K::TypeAlias) {
            let id = all[0].1;
            let mut want = String::new();
            let mut cs = id.chars();
            if let Some(c) = cs.next() {
                // `Char.uppercaseChar`: one character.
                let up: Vec<char> = c.to_uppercase().collect();
                want.push(if up.len() == 1 { up[0] } else { c });
                want.push_str(cs.as_str());
            }
            if name != want {
                out.ktlint(0, format!("File '{name}.kt' contains a single top level declaration and should be named '{want}.kt'"));
                out.sig_visiting(0);
            }
            return;
        }
        pascal_case(name, out);
    }
}

fn pascal_case(name: &str, out: &mut Sink) {
    if !pascal().matches(name) {
        out.ktlint(0, format!("File name '{name}.kt' should conform PascalCase"));
        out.sig_visiting(0);
    }
}
