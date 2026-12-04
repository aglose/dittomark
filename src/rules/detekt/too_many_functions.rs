//! detekt `TooManyFunctions` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/TooManyFunctions.kt
//! Default options: {"allowedFunctionsPerFile": 11, "allowedFunctionsPerClass": 11, "allowedFunctionsPerInterface": 11, "allowedFunctionsPerObject": 11, "allowedFunctionsPerEnum": 11, "ignoreDeprecated": false, "ignorePrivate": false, "ignoreInternal": false, "ignoreOverridden": false, "ignoreAnnotatedFunctions": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "TooManyFunctions",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    per_file: i64,
    per_class: i64,
    per_interface: i64,
    per_object: i64,
    per_enum: i64,
    ignore_deprecated: bool,
    ignore_private: bool,
    ignore_internal: bool,
    ignore_overridden: bool,
    ignore_annotated_functions: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            per_file: 11,
            per_class: 11,
            per_interface: 11,
            per_object: 11,
            per_enum: 11,
            ignore_deprecated: false,
            ignore_private: false,
            ignore_internal: false,
            ignore_overridden: false,
            ignore_annotated_functions: Vec::new(),
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The name detekt's `hasAnnotation` compares: the annotation's type as a `KtUserType`, and that
/// type's own name (`referencedName`), so neither its qualifier nor its type arguments.
fn annotation_referenced_name<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let user_type = tree.child(tree.child(entry, K::TypeReference)?, K::UserType)?;
    let name = tree.children(user_type).filter(|&c| tree.k(c) == K::NameRef).last()?;
    let t = f.text(name);
    Some(if t.len() >= 2 && t[0] == b'`' { &t[1..t.len() - 1] } else { t })
}

/// Where detekt's `Entity.atPackageOrFirstDecl` is: at the package directive, which the compiler
/// creates even when the file has none. An empty one sits where the `package` keyword would have
/// been looked for: at the end of the file annotations, or at the very start of the file, before
/// any comment or blank line.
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

impl Rule {
    fn has_annotation(&self, f: &KtFile, fun: u32, pred: impl Fn(&[u8]) -> bool) -> bool {
        let tree = f.tree;
        let Some(list) = tree.child(fun, K::ModifierList) else { return false };
        // `annotationEntries`: the list's own entries and those grouped in `@[…]`.
        tree.children(list).any(|c| match tree.k(c) {
            K::AnnotationEntry => annotation_referenced_name(f, c).map_or(false, &pred),
            K::Annotation => tree.children(c).any(|e| tree.k(e) == K::AnnotationEntry && annotation_referenced_name(f, e).map_or(false, &pred)),
            _ => false,
        })
    }

    fn is_ignored_function(&self, f: &KtFile, fun: u32) -> bool {
        if !(self.ignore_deprecated || self.ignore_private || self.ignore_internal || self.ignore_overridden || !self.ignore_annotated_functions.is_empty()) {
            return false;
        }
        (self.ignore_deprecated && self.has_annotation(f, fun, |n| n == b"Deprecated"))
            || (self.ignore_private && f.has_modifier(fun, Soft::Private))
            || (self.ignore_internal && f.has_modifier(fun, Soft::Internal))
            || (self.ignore_overridden && f.has_modifier(fun, Soft::Override))
            || (!self.ignore_annotated_functions.is_empty() && self.has_annotation(f, fun, |n| self.ignore_annotated_functions.iter().any(|w| w.as_bytes() == n)))
    }

    /// The functions among a list of declarations that are not ignored.
    fn count(&self, f: &KtFile, decls: impl Iterator<Item = u32>) -> i64 {
        decls.filter(|&d| f.tree.k(d) == K::Fun && !self.is_ignored_function(f, d)).count() as i64
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.per_file = cfg.int("allowedFunctionsPerFile", 11);
        self.per_class = cfg.int("allowedFunctionsPerClass", 11);
        self.per_interface = cfg.int("allowedFunctionsPerInterface", 11);
        self.per_object = cfg.int("allowedFunctionsPerObject", 11);
        self.per_enum = cfg.int("allowedFunctionsPerEnum", 11);
        self.ignore_deprecated = cfg.bool("ignoreDeprecated", false);
        self.ignore_private = cfg.bool("ignorePrivate", false);
        self.ignore_internal = cfg.bool("ignoreInternal", false);
        self.ignore_overridden = cfg.bool("ignoreOverridden", false);
        self.ignore_annotated_functions = cfg.list("ignoreAnnotatedFunctions", &[]);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        if f.tree.len() == 0 {
            return;
        }
        // `isTopLevel` is "the parent is the file": in a script the parent is the script's
        // block, so a script has no top-level functions.
        let amount = if f.path.ends_with(".kts") { 0 } else { self.count(f, f.tree.children(0)) };
        if amount > self.per_file {
            let name = f.path.rsplit('/').next().unwrap_or(f.path);
            out.at(
                0,
                package_or_first_decl(f),
                format!("File '{}' with '{}' functions detected. The maximum allowed functions per file is set to '{}'", name, amount, self.per_file),
            );
        }
    }

    fn kinds(&self) -> &'static [K] {
        // An enum entry is a `KtClass` too: `visitClass` sees it, as a class that is neither
        // an interface nor an enum.
        &[K::Class, K::EnumEntry, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let amount = self.count(f, members(f, n));
        let kind = tree.k(n);
        let (what, per, allowed) = match kind {
            K::ObjectDeclaration => ("Object", "object", self.per_object),
            K::Class if is_interface(f, n) => ("Interface", "interface", self.per_interface),
            K::Class if is_enum(f, n) => ("Enum class", "enum class", self.per_enum),
            _ => ("Class", "class", self.per_class),
        };
        if amount <= allowed {
            return;
        }
        // The rule's `visitNamedFunction` does not go on into the function, so a class or an
        // object declared inside a function (a local class, an object literal) is never seen.
        if tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        // `name`: an object literal has none (Kotlin prints `null`), a companion object
        // without one is called `Companion`.
        let name = match f.name(n) {
            Some(name) => String::from_utf8_lossy(name),
            None if kind == K::ObjectDeclaration && is_companion(f, n) => "Companion".into(),
            None => "null".into(),
        };
        let msg = format!("{} '{}' with '{}' functions detected. The maximum allowed functions per {} is set to '{}'", what, name, amount, per, allowed);
        out.at(n, at_name(f, n), msg);
    }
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
