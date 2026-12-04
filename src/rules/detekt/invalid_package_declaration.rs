//! detekt `InvalidPackageDeclaration` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/InvalidPackageDeclaration.kt
//! Default options: {"aliases": ["PackageDirectoryMismatch"], "rootPackage": "", "requireRootInDeclaration": false}
//!
//! Not finished: detekt compares the package with the file's *absolute* directory, and a rule
//! sees only the path from the project root (`KtFile::path`). Most files are decided by that
//! alone, and for those this is exact (fixtures `InvalidPackageDeclaration`, `-root`, `-require`,
//! `-require-empty`). A file whose directory under the root is shorter than its package path and
//! agrees with the end of it (any file directly in the root, for one) is decided by the
//! directories above the root, which lintel does not hand to rules: `Fit::NeedsRoot`, fixture
//! `InvalidPackageDeclaration-absolute`. `IMPLEMENTED` stays false until a rule can ask for the
//! root's absolute path; `fits` already takes it, so that is then the one argument to change.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "InvalidPackageDeclaration",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["PackageDirectoryMismatch"],
};

pub struct Rule {
    root_package: String,
    require_root_in_declaration: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { root_package: String::new(), require_root_in_declaration: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Whether the file's directory ends with the path its package asks for.
#[derive(PartialEq, Debug)]
enum Fit {
    Yes,
    No,
    /// The directory under the project root is the end of the expected path, but not all of it:
    /// the directories above the root decide, and a rule cannot see them.
    NeedsRoot,
}

/// The package's segments, in order, as `FqName.pathSegments()` has them.
///
/// Quirk: the compiler joins the directive's identifiers (without their backticks) with dots into
/// one string, and the segments are that string split at its dots again. So a dot inside
/// backticks separates segments like any other: ``package `a.b` `` is the package `a.b`, expected
/// in the directory `a/b` and not in one called `a.b`.
fn segments<'a, 'f>(f: &'f KtFile<'a>, directive: u32) -> impl DoubleEndedIterator<Item = &'a [u8]> + Clone + 'f {
    f.tok_range(directive).filter(move |&t| f.tok(t).kind == T::Ident).flat_map(move |t| {
        let s = f.tok_text(t);
        let s = if s.len() >= 2 && s[0] == b'`' { &s[1..s.len() - 1] } else { s };
        s.split(|&b| b == b'.')
    })
}

/// `FqName.startsWith(FqName)` as the compiler has it, on the dotted strings: the other name is a
/// prefix that ends where a segment ends. Quirk: a name never starts with the root name `""`
/// (the character after an empty prefix is not a dot), so with `rootPackage` left empty
/// `requireRootInDeclaration` reports every package.
fn starts_with<'a>(package: impl Iterator<Item = &'a [u8]>, other: &str) -> bool {
    let mut this = package.enumerate().flat_map(|(i, seg)| (if i > 0 { Some(b'.') } else { None }).into_iter().chain(seg.iter().copied()));
    for b in other.bytes() {
        if this.next() != Some(b) {
            return false;
        }
    }
    matches!(this.next(), None | Some(b'.'))
}

/// `normalizedFilePath.endsWith("|$expectedPath")`, where the normalized path is the names of the
/// file's absolute directory joined with `|` and the expected path is `expected` joined with `|`
/// (given here last segment first). The comparison is of those two strings, as detekt's is: a
/// directory called `a.b` is not the package `a.b`, and the path must hold a name before the
/// expected ones (the leading `|`).
///
/// `dir` is the file's directory from the project root and `root` the root's absolute path, both
/// `/`-separated. Without `root` the answer is `NeedsRoot` when `dir` runs out first.
fn fits<'a>(root: Option<&str>, dir: &str, expected_reversed: impl Iterator<Item = &'a [u8]>) -> Fit {
    let above = root.map(|r| r.trim_matches('/'));
    // A root that is not the file system's has names of its own, and a separator after them.
    let separator = !dir.is_empty() && above.map_or(true, |r| !r.is_empty());
    // The normalized path, read backwards.
    let mut path = dir
        .bytes()
        .rev()
        .chain(separator.then_some(b'/'))
        .chain(above.unwrap_or("").bytes().rev())
        .map(|b| if b == b'/' { b'|' } else { b });
    for seg in expected_reversed {
        for &b in seg.iter().rev().chain(std::iter::once(&b'|')) {
            match path.next() {
                Some(known) if known == b => {}
                Some(_) => return Fit::No,
                None if root.is_some() => return Fit::No,
                None => return Fit::NeedsRoot,
            }
        }
    }
    Fit::Yes
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.root_package = cfg.str("rootPackage", "");
        self.require_root_in_declaration = cfg.bool("requireRootInDeclaration", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::PackageDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let package = segments(f, n);
        let count = package.clone().count();
        // The root package: nothing declared (the compiler's tree has an empty directive then).
        if count == 0 {
            return;
        }
        let has_root = starts_with(package.clone(), &self.root_package);
        if self.require_root_in_declaration && !has_root {
            out.node(f, n, "The package declaration is missing the root package");
            return;
        }
        // `packageName.withoutPrefix(rootPackageName)`
        let drop = if has_root { self.root_package.split('.').count() } else { 0 };
        if drop >= count {
            // The root package itself: any directory will do.
            return;
        }
        let dir = f.path.rfind('/').map_or("", |i| &f.path[..i]);
        // `None`: the root's absolute path, once a rule can know it.
        match fits(None, dir, package.rev().take(count - drop)) {
            Fit::Yes => {}
            // Without the root's own path, `NeedsRoot` can only be guessed: this is what detekt
            // says unless the directories above the root happen to spell the rest of the package.
            Fit::No | Fit::NeedsRoot => out.node(f, n, "The package declaration does not match the actual file location."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fit(root: Option<&str>, dir: &str, expected: &[&str]) -> Fit {
        fits(root, dir, expected.iter().rev().map(|s| s.as_bytes()))
    }

    #[test]
    fn decided_by_the_relative_directory() {
        assert_eq!(fit(None, "src/foo/bar", &["foo", "bar"]), Fit::Yes);
        assert_eq!(fit(None, "src/foo/bar", &["bar"]), Fit::Yes);
        assert_eq!(fit(None, "src/foo/bar", &["baz", "bar"]), Fit::No);
        assert_eq!(fit(None, "src/xbar", &["bar"]), Fit::No);
        assert_eq!(fit(None, "src/a.b", &["a", "b"]), Fit::No);
        // The whole directory: fits, under any root but the file system's.
        assert_eq!(fit(None, "foo/bar", &["foo", "bar"]), Fit::Yes);
    }

    #[test]
    fn decided_by_the_root() {
        assert_eq!(fit(None, "", &["foo"]), Fit::NeedsRoot);
        assert_eq!(fit(None, "bar", &["foo", "bar"]), Fit::NeedsRoot);
        assert_eq!(fit(Some("/work/foo"), "", &["foo"]), Fit::Yes);
        assert_eq!(fit(Some("/work/foo"), "bar", &["foo", "bar"]), Fit::Yes);
        assert_eq!(fit(Some("/work/foo/"), "bar", &["work", "foo", "bar"]), Fit::No);
        assert_eq!(fit(Some("/work/xfoo"), "bar", &["foo", "bar"]), Fit::No);
        assert_eq!(fit(Some("/work/foo"), "bar", &["x", "foo", "bar"]), Fit::No);
        assert_eq!(fit(Some("/foo"), "", &["foo"]), Fit::No);
        assert_eq!(fit(Some("/"), "foo/bar", &["foo", "bar"]), Fit::No);
        assert_eq!(fit(Some("/"), "foo/bar", &["bar"]), Fit::Yes);
    }
}
