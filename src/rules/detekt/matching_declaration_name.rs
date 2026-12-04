//! detekt `MatchingDeclarationName` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/MatchingDeclarationName.kt
//! Default options: {"mustBeFirst": true, "multiplatformTargets": ["ios", "android", "js", "jvm", "native", "iosArm64", "iosX64", "macosX64", "mingwX64", "linuxX64"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MatchingDeclarationName",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    must_be_first: bool,
    /// `.<target>.kt` for each of `multiplatformTargets`, then `.kt` and `.kts`: the first of
    /// these a file name ends with is taken off it.
    suffixes: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { must_be_first: true, suffixes: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The kinds that are a declaration directly in a file (`KtFile.declarations`). detekt's files
/// have stubs, so these are the stubbed declaration kinds: a destructuring declaration, which has
/// no stub, is not among them (`val (a, b) = …` above a class does not stop the class from being
/// the first declaration).
fn is_file_declaration(k: K) -> bool {
    matches!(k, K::Class | K::ObjectDeclaration | K::Fun | K::Property | K::TypeAlias)
}

/// Something else at the top level of a `.kt` file: not valid Kotlin. The compiler skips such
/// tokens one by one, but reads a `{` among them as the body of a function without a header, so
/// the block becomes a (nameless) function declaration: `init { }` or a stray `{ }` above a
/// class is a declaration before it. lintel's parser reads the top level as statements instead.
fn has_stray_block(f: &KtFile, n: u32) -> bool {
    f.tok_range(n).any(|t| f.tok(t).kind == T::LBrace)
}

impl Rule {
    /// `fileNameWithoutSuffix`.
    fn file_name_without_suffix<'a>(&self, path: &'a str) -> &'a str {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        for suffix in &self.suffixes {
            if let Some(stripped) = name.strip_suffix(suffix.as_str()) {
                return stripped;
            }
        }
        name
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.must_be_first = cfg.bool("mustBeFirst", true);
        let targets = cfg.list("multiplatformTargets", &["ios", "android", "js", "jvm", "native", "iosArm64", "iosX64", "macosX64", "mingwX64", "linuxX64"]);
        self.suffixes = targets.iter().map(|t| format!(".{t}.kt")).collect();
        self.suffixes.push(".kt".to_string());
        self.suffixes.push(".kts".to_string());
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        // A script's only declaration is its `KtScript`, which holds everything else: no class
        // is ever a declaration of the file itself.
        if f.path.ends_with(".kts") {
            return;
        }
        let tree = f.tree;
        let file = 0;

        // The file's classes and objects that are not `private`; there must be exactly one.
        let mut first_declaration = None;
        let mut only = None;
        for c in tree.children(file) {
            let k = tree.k(c);
            if !is_file_declaration(k) {
                continue;
            }
            if first_declaration.is_none() {
                first_declaration = Some(c);
            }
            if matches!(k, K::Class | K::ObjectDeclaration) && !f.has_modifier(c, Soft::Private) {
                if only.is_some() {
                    return;
                }
                only = Some(c);
            }
        }
        let Some(declaration) = only else { return };
        if self.must_be_first {
            if first_declaration != Some(declaration) {
                return;
            }
            // Only looked at for a file with something that is not a declaration above its class.
            let stray = tree.children(file).take_while(|&c| c != declaration).any(|c| {
                !matches!(tree.k(c), K::FileAnnotationList | K::PackageDirective | K::ImportList) && has_stray_block(f, c)
            });
            if stray {
                return;
            }
        }

        let filename = self.file_name_without_suffix(f.path);
        // `declaration.name`: none for a class or object without a name, which Kotlin prints as
        // "null". (`KtObjectDeclaration.getName()` answers "Companion" for a nameless companion
        // object, but not for a top-level one, and only those are looked at here.)
        let name = f.name(declaration);
        if name == Some(filename.as_bytes()) {
            return;
        }
        // A type alias named after the file makes the file's name a fair one.
        if tree.children(file).any(|c| tree.k(c) == K::TypeAlias && f.name(c) == Some(filename.as_bytes())) {
            return;
        }

        // `Entity.atName(declaration)`, but detekt then swaps the entity's element for the file:
        // only `@file:Suppress` silences this rule, not `@Suppress` on the declaration.
        let off = match f.name_node(declaration) {
            Some(n) => f.span(n).0,
            None => psi_start(f, declaration),
        };
        let name = name.map_or(std::borrow::Cow::Borrowed("null"), String::from_utf8_lossy);
        out.at(file, off, format!("The file name '{filename}' does not match the name of the single top-level declaration '{name}'."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kotlin::KtWorkspace;

    /// The (line, column) of everything the rule reports in a file of this name.
    fn run(path: &str, src: &str) -> Vec<(u32, u32)> {
        let mut ws = KtWorkspace::default();
        if path.ends_with(".kts") { ws.parse_script(src.as_bytes()) } else { ws.parse(src.as_bytes()) }
        let f = KtFile::new(path, src.as_bytes(), &ws.lexed, &ws.tree);
        let rule = Rule::default();
        let mut out = Sink::new();
        rule.file(&f, &mut out);
        for n in 0..ws.tree.len() {
            if rule.kinds().contains(&ws.tree.k(n)) {
                rule.node(&f, n, &mut out);
            }
        }
        out.raw.iter().map(|r| ws.lexed.line_col(src.as_bytes(), r.off)).collect()
    }

    // The engine does not run detekt rules on scripts yet, so `lintel parity` cannot show this:
    // detekt reports nothing on the script fixture (its expected.xml).
    #[test]
    fn a_script_has_no_classes_of_its_own() {
        let src = include_str!("../../../tests/fixtures/detekt/MatchingDeclarationName-script/Script.kts");
        assert_eq!(run("more/Script.kts", src), []);
        assert_eq!(run("more/Script.kt", src), [(1, 7)]);
        assert_eq!(run("more/NotScript.kt", src), []);
    }
}
