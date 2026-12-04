//! detekt `UndocumentedPublicClass` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/UndocumentedPublicClass.kt
//! Default options: {"searchInNestedClass": true, "searchInInnerClass": true, "searchInInnerObject": true, "searchInInnerInterface": true, "searchInProtectedClass": false, "ignoreDefaultCompanionObject": false}
//!
//! This file also holds what the rules of the `comments` set share (`pub(super)`) apart from
//! the KDoc reader: the compiler's `isPublic` / `isLocal` / `containingClassOrObject`, which
//! these rules are written in terms of, and `Entity.atName`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UndocumentedPublicClass",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

// ------------------------------------------------------------------------------------------
// Shared by the comments rules
// ------------------------------------------------------------------------------------------

pub(super) const M_PRIVATE: u8 = 1;
pub(super) const M_PUBLIC: u8 = 2;
pub(super) const M_INTERNAL: u8 = 4;
pub(super) const M_PROTECTED: u8 = 8;
pub(super) const M_OVERRIDE: u8 = 16;
pub(super) const M_COMPANION: u8 = 32;
pub(super) const M_INNER: u8 = 64;

/// The modifiers of a declaration these rules ask about, in one pass over its modifier list.
pub(super) fn modifiers(f: &KtFile, decl: u32) -> u8 {
    let tree = f.tree;
    let Some(list) = tree.child(decl, K::ModifierList) else { return 0 };
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    let mut m = 0;
    while t < end {
        // Annotations are the list's children; the keywords are its own tokens.
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        m |= match f.tok(t).soft() {
            Soft::Private => M_PRIVATE,
            Soft::Public => M_PUBLIC,
            Soft::Internal => M_INTERNAL,
            Soft::Protected => M_PROTECTED,
            Soft::Override => M_OVERRIDE,
            Soft::Companion => M_COMPANION,
            Soft::Inner => M_INNER,
            _ => 0,
        };
        t += 1;
    }
    m
}

#[inline]
fn is_class_or_object(k: K) -> bool {
    matches!(k, K::Class | K::ObjectDeclaration | K::EnumEntry)
}

/// `KtDeclaration.containingClassOrObject`: the class whose body, or whose primary constructor's
/// parameter list, the declaration is directly in. A `companion { }` block's body counts as the
/// body of the class the block is in.
pub(super) fn containing_class_or_object(f: &KtFile, decl: u32) -> Option<u32> {
    let tree = f.tree;
    let p = tree.parent_of(decl)?;
    match tree.k(p) {
        K::ClassBody => {
            let owner = tree.parent_of(p)?;
            match tree.k(owner) {
                K::CompanionBlock => containing_class_or_object(f, owner),
                k if is_class_or_object(k) => Some(owner),
                _ => None,
            }
        }
        K::Class | K::ObjectDeclaration | K::EnumEntry => Some(p),
        K::ValueParameterList => {
            let ctor = tree.parent_of(p).filter(|&c| tree.k(c) == K::PrimaryConstructor)?;
            tree.parent_of(ctor).filter(|&c| is_class_or_object(tree.k(c)))
        }
        _ => None,
    }
}

fn has_val_or_var(f: &KtFile, param: u32) -> bool {
    f.own_token(param, T::Val).is_some() || f.own_token(param, T::Var).is_some()
}

/// `KtPsiUtil.isLocal(declaration)`: whether `getEnclosingElementForLocalDeclaration` finds an
/// enclosing element. Ported branch by branch; the order of the checks matters.
pub(super) fn is_local(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let mut decl = decl;
    match tree.k(decl) {
        // A type parameter is as local as the declaration it belongs to.
        K::TypeParameter => {
            const NAMED: &[K] = &[
                K::Class,
                K::ObjectDeclaration,
                K::EnumEntry,
                K::Fun,
                K::Property,
                K::TypeAlias,
                K::PrimaryConstructor,
                K::SecondaryConstructor,
                K::ValueParameter,
                K::TypeParameter,
                K::DestructuringEntry,
                K::FunctionLiteral,
            ];
            match tree.ancestor(decl, NAMED) {
                Some(d) => decl = d,
                None => return false,
            }
        }
        K::ValueParameter => {
            // A parameter anywhere inside a function type is local to that type.
            if tree.ancestor(decl, &[K::FunctionType]).is_some() {
                return true;
            }
            let parent = tree.parent_of(decl);
            let grand = parent.and_then(|p| tree.parent_of(p));
            let gk = grand.map(|g| tree.k(g));
            if gk == Some(K::PrimaryConstructor) && has_val_or_var(f, decl) {
                // A `val`/`var` constructor parameter is as local as its class.
                return match grand.and_then(|g| tree.parent_of(g)) {
                    Some(class) => is_local(f, class),
                    None => false,
                };
            } else if gk == Some(K::Fun) && parent.map(|p| tree.k(p)) != Some(K::For) {
                // A function's parameter is as local as the function.
                decl = grand.unwrap();
            }
        }
        _ => {}
    }

    // `isNonLocalCallable`: a property or function that is a member or top-level.
    let non_local_callable = match tree.k(decl) {
        K::Property => !crate::rules::psi::is_local(f, decl),
        K::Fun => matches!(tree.parent_of(decl).map(|p| tree.k(p)), Some(K::File) | Some(K::ClassBody)),
        K::PrimaryConstructor | K::SecondaryConstructor => true,
        _ => false,
    };

    let mut cur = tree.parent_of(decl);
    while let Some(c) = cur {
        let k = tree.k(c);
        if k == K::File {
            return false;
        }
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        // A script's statements (its block) are not local, nor is anything they hold that the
        // checks below have not already called local.
        if pk == Some(K::Script) {
            return false;
        }
        match k {
            K::ClassInitializer => return true,
            K::Property | K::Fun | K::FunctionLiteral | K::PrimaryConstructor | K::SecondaryConstructor => {
                if pk == Some(K::File) {
                    return true;
                }
                // A declaration in a script's own function or property is local to the script.
                if pk == Some(K::Block) && parent.and_then(|p| tree.parent_of(p)).map(|g| tree.k(g)) == Some(K::Script) {
                    return true;
                }
                if pk == Some(K::ClassBody) {
                    // ... unless it is a member of an object expression (`object : X { … }`).
                    let class = parent.and_then(|p| tree.parent_of(p));
                    let in_object_literal = class.map_or(false, |cl| {
                        tree.k(cl) == K::ObjectDeclaration && tree.parent_of(cl).map(|x| tree.k(x)) == Some(K::ObjectLiteral)
                    });
                    if !in_object_literal {
                        return true;
                    }
                }
            }
            K::ValueParameter => return true,
            K::ValueArgument | K::LambdaArgument => {
                if !non_local_callable {
                    return true;
                }
            }
            K::Block => {
                if !non_local_callable || pk != Some(K::FunctionLiteral) {
                    return true;
                }
            }
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                // entry > supertype list > class
                if let Some(class) = parent.and_then(|p| tree.parent_of(p)) {
                    if is_class_or_object(tree.k(class)) && tree.parent_of(class).map(|x| tree.k(x)) != Some(K::ObjectLiteral) {
                        return true;
                    }
                }
            }
            // An enum entry's arguments are a `KtSuperTypeCallEntry` in the compiler's tree
            // (entry > initializer list > call entry); here they hang off the entry itself.
            K::ValueArgumentList if pk == Some(K::EnumEntry) => return true,
            _ => {}
        }
        cur = parent;
    }
    false
}

/// `KtModifierListOwner.isPublic`: not local, and no visibility modifier other than `public`.
pub(super) fn is_public(f: &KtFile, decl: u32) -> bool {
    modifiers(f, decl) & (M_PRIVATE | M_INTERNAL | M_PROTECTED) == 0 && !is_local(f, decl)
}

/// detekt's `isPublicInherited`: every containing class or object is public (or protected, if
/// those count).
pub(super) fn is_public_inherited(f: &KtFile, decl: u32, protected_counts: bool) -> bool {
    let mut class = containing_class_or_object(f, decl);
    while let Some(c) = class {
        let m = modifiers(f, c);
        let protected = protected_counts && m & M_PROTECTED != 0;
        if !protected && (m & (M_PRIVATE | M_INTERNAL | M_PROTECTED) != 0 || is_local(f, c)) {
            return false;
        }
        class = containing_class_or_object(f, c);
    }
    true
}

#[inline]
pub(super) fn contains(hay: &[u8], needle: &[u8]) -> bool {
    find(hay, needle).is_some()
}

pub(super) fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if hay.len() < needle.len() {
        return None;
    }
    let first = needle[0];
    let last = hay.len() - needle.len();
    let mut i = 0;
    while i <= last {
        match hay[i..=last].iter().position(|&b| b == first) {
            None => return None,
            Some(p) => {
                i += p;
                if &hay[i..i + needle.len()] == needle {
                    return Some(i);
                }
                i += 1;
            }
        }
    }
    None
}

/// `nameAsSafeName`: the declaration's name, `Companion` for a companion object without one, and
/// the compiler's placeholder for anything else that has none.
pub(super) fn safe_name<'a>(f: &KtFile<'a>, decl: u32) -> std::borrow::Cow<'a, str> {
    match f.name(decl) {
        Some(n) => String::from_utf8_lossy(n),
        None => match f.tree.k(decl) {
            K::ObjectDeclaration if modifiers(f, decl) & M_COMPANION != 0 && !is_top_level(f, decl) => "Companion".into(),
            // A constructor is named after its class.
            K::PrimaryConstructor | K::SecondaryConstructor => match containing_class_or_object(f, decl) {
                Some(c) => safe_name(f, c),
                None => "<no name provided>".into(),
            },
            _ => "<no name provided>".into(),
        },
    }
}

/// `Entity.atName(declaration)`: its name, or for a declaration without one its start as the
/// compiler's tree has it (at the comments its parser binds to it).
pub(super) fn report_at_name(f: &KtFile, decl: u32, out: &mut Sink, msg: String) {
    match f.name_node(decl) {
        Some(n) => out.at(decl, f.span(n).0, msg),
        None => out.at(decl, psi_start(f, decl), msg),
    }
}

// ------------------------------------------------------------------------------------------
// The rule
// ------------------------------------------------------------------------------------------

pub struct Rule {
    search_in_nested_class: bool,
    search_in_inner_class: bool,
    search_in_inner_object: bool,
    search_in_inner_interface: bool,
    search_in_protected_class: bool,
    ignore_default_companion_object: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            search_in_nested_class: true,
            search_in_inner_class: true,
            search_in_inner_object: true,
            search_in_inner_interface: true,
            search_in_protected_class: false,
            ignore_default_companion_object: false,
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// Whether `visitObjectDeclaration` returns early for this object, reporting nothing and not
    /// visiting what is inside it: when objects are not searched, for a local object (an object
    /// expression's included), and for a "default" companion that is not public or is ignored.
    ///
    /// A default companion is one whose name is `Companion` without being written as exactly
    /// that: no name at all, or (detekt's quirk) the name in backticks. A protected one is not
    /// public, so it is skipped even when protected classes are searched.
    fn skips_object(&self, f: &KtFile, o: u32) -> bool {
        if !self.search_in_inner_object || is_local(f, o) {
            return true;
        }
        if modifiers(f, o) & M_COMPANION == 0 || is_top_level(f, o) {
            return false;
        }
        let default = match f.name_node(o) {
            None => true,
            Some(name) => f.name(o) == Some(b"Companion") && f.text(name) != b"Companion",
        };
        default && (self.ignore_default_companion_object || !is_public(f, o))
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.search_in_nested_class = cfg.bool("searchInNestedClass", true);
        self.search_in_inner_class = cfg.bool("searchInInnerClass", true);
        self.search_in_inner_object = cfg.bool("searchInInnerObject", true);
        self.search_in_inner_interface = cfg.bool("searchInInnerInterface", true);
        self.search_in_protected_class = cfg.bool("searchInProtectedClass", false);
        self.ignore_default_companion_object = cfg.bool("ignoreDefaultCompanionObject", false);
    }

    // `KtEnumEntry` is a `KtClass` too, but `reportIfUndocumented` never reports one.
    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let m = modifiers(f, n);
        // `isPublicNotOverridden(searchInProtectedClass)`, the part the modifiers decide.
        if m & (M_PRIVATE | M_INTERNAL | M_OVERRIDE) != 0 || (m & M_PROTECTED != 0 && !self.search_in_protected_class) {
            return;
        }
        let protected = m & M_PROTECTED != 0;
        if f.tree.k(n) == K::Class {
            let top = is_top_level(f, n);
            let requires = top
                || if is_interface(f, n) {
                    self.search_in_inner_interface
                } else if m & M_INNER != 0 {
                    self.search_in_inner_class
                } else {
                    self.search_in_nested_class
                };
            if !requires {
                return;
            }
        } else if self.skips_object(f, n) {
            return;
        }
        if doc_comment(f, n).is_some() {
            return;
        }
        if !is_public_inherited(f, n, self.search_in_protected_class) {
            return;
        }
        // `isPublic || isProtected()`: only `isPublic` asks whether the declaration is local. (A
        // local object is skipped by `skips_object`.)
        if !protected && is_local(f, n) {
            return;
        }
        // `visitObjectDeclaration` does not call `super` for an object it skips, so nothing
        // inside one is visited: not its nested classes, nor anything deeper.
        let tree = f.tree;
        let mut cur = tree.parent_of(n);
        while let Some(a) = cur {
            if tree.k(a) == K::ObjectDeclaration && self.skips_object(f, a) {
                return;
            }
            cur = tree.parent_of(a);
        }
        report_at_name(f, n, out, format!("{} is missing required documentation.", safe_name(f, n)));
    }
}
