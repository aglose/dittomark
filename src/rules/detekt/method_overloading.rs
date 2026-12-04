//! detekt `MethodOverloading` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/MethodOverloading.kt
//! Default options: {"allowedOverloads": 6}

use crate::rules::prelude::*;
use std::cmp::Ordering;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MethodOverloading",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_overloads: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_overloads: 6 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// What detekt counts a function under: its name, and for an extension the text of its receiver
/// type before it (`receiver.text + '.' + name`), exactly as written.
#[derive(Clone, Copy)]
struct Key<'a> {
    receiver: Option<&'a [u8]>,
    name: &'a [u8],
}

impl Key<'_> {
    /// The bytes of the string detekt builds. A receiver written over several lines has its
    /// line breaks in it, and the compiler reads a file with every line break turned into
    /// `\n`: in a file with CRLF line endings the `\r` is not part of the text.
    fn bytes(&self) -> impl Iterator<Item = u8> + '_ {
        let (receiver, dot): (&[u8], &[u8]) = match self.receiver {
            Some(r) => (r, b"."),
            None => (b"", b""),
        };
        let line_breaks = (0..receiver.len()).filter_map(move |i| match receiver[i] {
            b'\r' if receiver.get(i + 1) == Some(&b'\n') => None,
            b'\r' => Some(b'\n'),
            b => Some(b),
        });
        line_breaks.chain(dot.iter().copied()).chain(self.name.iter().copied())
    }

    fn cmp(&self, other: &Key) -> Ordering {
        self.bytes().cmp(other.bytes())
    }
}

/// `visitMethod`: the key of a function, or none if it is not counted.
fn key<'a>(f: &KtFile<'a>, fun: u32) -> Option<Key<'a>> {
    let tree = f.tree;
    let name_node = f.name_node(fun)?;
    // `isOverriddenInsideEnumEntry`: `containingClass()` is the nearest `KtClass` around the
    // function, which an enum entry is and an object is not; so an override in an object nested
    // in an enum entry is left out as well.
    if tree.ancestor(fun, &[K::Class, K::EnumEntry]).map(|c| tree.k(c)) == Some(K::EnumEntry) && is_override(f, fun) {
        return None;
    }
    let receiver = receiver_type(f, fun).map(|r| {
        // The receiver's text runs up to the `.` before the name. (Read from the tokens: the
        // tree's type reference stops short of the `?` of a nullable receiver, which the lexer
        // joins with the dot into one `?.` token.)
        let start = f.span(r).0;
        let before_name = f.tok(tree.tok_start[name_node as usize].saturating_sub(1));
        let end = match before_name.kind {
            T::SafeAccess => before_name.start + 1,
            T::Dot => f.tok(tree.tok_start[name_node as usize] - 2).end,
            _ => f.span(r).1,
        };
        &f.src[start as usize..end.max(start) as usize]
    });
    Some(Key { receiver, name: f.name(fun)? })
}

/// `Entity.atPackageOrFirstDecl`: at the package directive, which the compiler creates even
/// when the file has none. An empty one sits where the `package` keyword would have been looked
/// for: at the end of the file annotations, or at the very start of the file, before any comment
/// or blank line.
fn package_or_first_decl(f: &KtFile) -> u32 {
    let tree = f.tree;
    let mut at = 0;
    for c in tree.children(0) {
        match tree.k(c) {
            K::PackageDirective => return f.span(c).0,
            K::FileAnnotationList => at = f.span(c).1,
            _ => break,
        }
    }
    at
}

/// `Entity.atName` of a class or an object: its name; without one, the declaration itself, which
/// for a companion object starts at the comments the compiler binds to it. The object of an
/// object literal is not parsed as a declaration and has no comments bound.
fn at_name(f: &KtFile, n: u32) -> u32 {
    match f.name_node(n) {
        Some(name) => f.span(name).0,
        None if f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral) => f.span(n).0,
        None => psi_start(f, n),
    }
}

impl Rule {
    /// Count the functions by key and report every key counted more often than allowed, at
    /// `off`. `funs` yields the functions `visitMethod` is called with.
    fn check<I: Iterator<Item = u32>>(&self, f: &KtFile, funs: impl Fn() -> I, node: u32, off: impl Fn() -> u32, out: &mut Sink) {
        // Fewer functions than the threshold cannot hold an overload set above it.
        if (funs().count() as i64) <= self.allowed_overloads {
            return;
        }
        let mut keys: Vec<Key> = funs().filter_map(|fun| key(f, fun)).collect();
        keys.sort_unstable_by(|a, b| a.cmp(b));
        let mut i = 0;
        while i < keys.len() {
            let mut j = i + 1;
            while j < keys.len() && keys[i].cmp(&keys[j]) == Ordering::Equal {
                j += 1;
            }
            if (j - i) as i64 > self.allowed_overloads {
                let name: Vec<u8> = keys[i].bytes().collect();
                out.at(node, off(), format!("The method '{}' is overloaded {} times.", String::from_utf8_lossy(&name), j - i));
            }
            i = j;
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_overloads = cfg.int("allowedOverloads", 6);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        // The file's own functions (`getChildrenOfType`): a script has none, its declarations
        // are children of the script's block.
        if tree.len() == 0 || f.path.ends_with(".kts") {
            return;
        }
        let funs = || tree.children(0).filter(|&c| tree.k(c) == K::Fun);
        self.check(f, funs, 0, || package_or_first_decl(f), out);
    }

    fn kinds(&self) -> &'static [K] {
        // `KtClassOrObject`: classes, objects (the one in an object literal too) and enum entries.
        &[K::Class, K::EnumEntry, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(body) = tree.child(n, K::ClassBody) else { return };
        // The body's functions, then those of each of its enum entries' bodies. (The entries
        // are visited as classes of their own as well.)
        let funs = || {
            tree.children(body).flat_map(|c| {
                let (own, entry_body) = match tree.k(c) {
                    K::Fun => (Some(c), None),
                    K::EnumEntry => (None, tree.child(c, K::ClassBody)),
                    _ => (None, None),
                };
                own.into_iter().chain(entry_body.into_iter().flat_map(|b| tree.children(b).filter(|&m| tree.k(m) == K::Fun)))
            })
        };
        self.check(f, funs, n, || at_name(f, n), out);
    }
}
