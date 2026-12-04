//! What ktlint's import rules ask of an import directive (`KtImportDirective.importPath`), and the
//! patterns of `ij_kotlin_imports_layout` / `ij_kotlin_packages_to_use_import_on_demand`
//! (`PatternEntry`).

use crate::kotlin::{KtFile, K, T};

/// An import's path, as the compiler gives it: the imported name with backticks removed, whether
/// it ends in `.*`, and its alias.
pub struct ImportPath {
    pub fq: String,
    pub all_under: bool,
    pub alias: Option<String>,
}

impl ImportPath {
    /// `ImportPath.pathStr`: the name, with `.*` when it imports everything under it.
    pub fn path_str(&self) -> String {
        if self.all_under {
            format!("{}.*", self.fq)
        } else {
            self.fq.clone()
        }
    }
}

fn unquote(s: &[u8]) -> String {
    let s = String::from_utf8_lossy(s);
    match s.strip_prefix('`').and_then(|t| t.strip_suffix('`')) {
        Some(t) => t.to_string(),
        None => s.into_owned(),
    }
}

/// The path of an import directive, `None` where the compiler has none (no name after `import`)
/// or where dittomark does not know it as the compiler does (a directive with an error or a
/// comment inside).
pub fn import_path(f: &KtFile, n: u32) -> Option<ImportPath> {
    let tree = f.tree;
    if tree.descendants(n).any(|d| tree.k(d) == K::Error) {
        return None;
    }
    let toks = f.tok_range(n);
    let (s, e) = f.span(n);
    if !crate::kotlin::leaves::comments_in(f, s, e).is_empty() {
        return None;
    }
    let mut fq = String::new();
    let mut all_under = false;
    let mut alias = None;
    let mut it = toks.skip(1).peekable();
    let mut expect_name = true;
    while let Some(t) = it.next() {
        match f.tok(t).kind {
            T::Ident if expect_name => {
                fq.push_str(&unquote(f.tok_text(t)));
                expect_name = false;
            }
            T::Dot if !expect_name => {
                if it.peek().is_some_and(|&n| f.tok(n).kind == T::Mul) {
                    it.next();
                    all_under = true;
                } else {
                    fq.push('.');
                    expect_name = true;
                }
            }
            T::As => {
                let a = it.next()?;
                if f.tok(a).kind != T::Ident {
                    return None;
                }
                alias = Some(unquote(f.tok_text(a)));
            }
            T::Semi => {}
            _ => return None,
        }
    }
    if fq.is_empty() || expect_name {
        return None;
    }
    Some(ImportPath { fq, all_under, alias })
}

/// One entry of an import layout (`PatternEntry`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PatternEntry {
    pub package: String,
    pub with_subpackages: bool,
    pub has_alias: bool,
}

impl PatternEntry {
    pub fn new(package: &str, with_subpackages: bool, has_alias: bool) -> PatternEntry {
        PatternEntry { package: package.strip_suffix(".*").unwrap_or(package).to_string(), with_subpackages, has_alias }
    }

    pub fn blank_line() -> PatternEntry {
        PatternEntry::new("|", true, false)
    }

    pub fn all_other() -> PatternEntry {
        PatternEntry::new("*", true, false)
    }

    pub fn all_other_alias() -> PatternEntry {
        PatternEntry::new("^", true, true)
    }

    fn matches_package_name(&self, other: &str) -> bool {
        if *self == Self::all_other() || *self == Self::all_other_alias() {
            return true;
        }
        if *self == Self::blank_line() {
            return false;
        }
        if let Some(rest) = other.strip_prefix(self.package.as_str()) {
            if rest.is_empty() {
                return true;
            }
            if self.with_subpackages && rest.starts_with('.') {
                return true;
            }
        }
        false
    }

    pub fn matches(&self, import: &ImportPath) -> bool {
        let p = import.path_str();
        self.matches_package_name(p.strip_suffix(".*").unwrap_or(&p))
    }

    pub fn is_better_match_than(&self, entry: Option<&PatternEntry>, import: &ImportPath) -> bool {
        if self.has_alias != import.alias.is_some() || !self.matches_package_name(&import.path_str()) {
            return false;
        }
        let Some(entry) = entry else { return true };
        if entry.has_alias != self.has_alias {
            false
        } else if *self == Self::all_other() {
            false
        } else if *entry == Self::all_other() {
            true
        } else if entry.with_subpackages != self.with_subpackages {
            !self.with_subpackages
        } else {
            entry.package.matches('.').count() < self.package.matches('.').count()
        }
    }
}

/// `ij_kotlin_packages_to_use_import_on_demand` (`NoWildcardImportsRule.parseAllowedWildcardImports`):
/// split on `,` without trimming; `a.**` is `a` with its subpackages.
pub fn parse_allowed_wildcard_imports(v: &str) -> Vec<PatternEntry> {
    v.split(',')
        .map(|it| match it.strip_suffix("**") {
            Some(p) => PatternEntry::new(&format!("{p}*"), true, false),
            None => PatternEntry::new(it, false, false),
        })
        .collect()
}
