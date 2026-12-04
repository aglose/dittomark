//! detekt `RedundantVisibilityModifier` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/RedundantVisibilityModifier.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RedundantVisibilityModifier",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["RedundantVisibilityModifierRule"],
};

#[derive(Default)]
pub struct Rule;

/// Whether a modifier list has `public` and `internal` among its own tokens (the ones not inside
/// an annotation), in one pass.
fn public_internal(f: &KtFile, list: u32) -> (bool, bool) {
    let tree = f.tree;
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    let (mut public, mut internal) = (false, false);
    while t < end {
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        match f.tok(t).soft() {
            Soft::Public => public = true,
            Soft::Internal => internal = true,
            _ => {}
        }
        t += 1;
    }
    (public, internal)
}

/// `KtClassOrObject.isLocal`: the class is declared somewhere inside an expression or a body (a
/// function, an initializer, an accessor, a lambda, an argument, a default value) rather than
/// in the file or as a member of a chain of non-local classes. An object literal is always inside
/// an expression, so it is always local; a class nested in a local class is local too.
fn is_local_class(f: &KtFile, class: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(class);
    while let Some(p) = cur {
        match tree.k(p) {
            K::File => return false,
            // A script's declarations are its members, not local (`if (parent is KtScript)
            // return null`).
            K::Block if tree.parent_of(p).map(|s| tree.k(s)) == Some(K::Script) => return false,
            K::ClassBody | K::Class | K::ObjectDeclaration | K::EnumEntry => cur = tree.parent_of(p),
            _ => return true,
        }
    }
    false
}

/// `PsiElement.name` of a declaration, as detekt interpolates it: a constructor has the name of
/// its class, a companion object without a name is `Companion`, and what has no name at all (an
/// `init` block, a destructuring declaration) is `null`.
fn psi_name<'a>(f: &KtFile<'a>, decl: u32) -> std::borrow::Cow<'a, str> {
    let tree = f.tree;
    match tree.k(decl) {
        K::PrimaryConstructor | K::SecondaryConstructor => {
            let mut class = tree.parent_of(decl);
            if class.map(|c| tree.k(c)) == Some(K::ClassBody) {
                class = class.and_then(|c| tree.parent_of(c));
            }
            match class {
                Some(c) => psi_name(f, c),
                None => "null".into(),
            }
        }
        K::Class | K::ObjectDeclaration | K::Fun | K::Property | K::TypeAlias | K::ValueParameter | K::EnumEntry => match f.name(decl) {
            Some(name) => String::from_utf8_lossy(name),
            None if tree.k(decl) == K::ObjectDeclaration && is_companion(f, decl) && !is_top_level(f, decl) => "Companion".into(),
            None => "null".into(),
        },
        _ => "null".into(),
    }
}

/// Where a parameter starts in PSI: at the doc comment before it, if there is one (the Kotlin
/// parser binds only doc comments to a parameter, not plain ones).
fn start_with_doc(f: &KtFile, n: u32) -> u32 {
    let first = f.span(n).0;
    let t = f.tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    match comments[lo..hi].iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        Some(c) => c.start,
        None => first,
    }
}

/// Where a member of a class body starts in PSI: at the comments the Kotlin parser binds to it.
/// (`psi_start` is this for the common layouts; the binders are followed here to the letter.)
///
/// The whitespace and comments between the previous token and the member are handed out in two
/// steps. `TrailingCommentsBinder`: if the previous token ends a sibling member, the plain comments
/// that follow it on its line are that sibling's (an enum entry includes its `,` or `;`).
/// `PrecedingCommentsBinder` gets the rest: the nearest doc comment if there is one; otherwise it
/// walks back until a gap of more than one line break and takes the earliest comment that starts
/// a line or is the very first thing after the previous token (`{/* c */ internal fun f()`).
/// A comment that shares its line with code before it is skipped over, not a stop.
fn member_start(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let first = f.span(n).0;
    let t = tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    let mut rest = &comments[lo..hi];
    if rest.is_empty() {
        return first;
    }
    let has_nl = |a: u32, b: u32| f.src[a as usize..b as usize].contains(&b'\n');
    let mut rest_start = prev_end;
    let sibling = tree.parent_of(n).and_then(|p| tree.children(p).take_while(|&c| c != n).last());
    let ends_sibling = sibling.map_or(false, |s| {
        let end = tree.tok_end[s as usize];
        end == t || (tree.k(s) == K::EnumEntry && end + 1 == t && matches!(f.tok(end).kind, T::Comma | T::Semi))
    });
    if ends_sibling {
        while let Some(c) = rest.first() {
            if c.kind == CommentKind::KDoc || has_nl(rest_start, c.start) {
                break;
            }
            rest_start = c.end;
            rest = &rest[1..];
        }
    }
    if let Some(c) = rest.iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        return c.start;
    }
    let mut start = first;
    let mut next = first;
    for (i, c) in rest.iter().enumerate().rev() {
        if f.src[c.end as usize..next as usize].iter().filter(|&&b| b == b'\n').count() > 1 {
            break;
        }
        let before = if i == 0 { rest_start } else { rest[i - 1].end };
        if (i == 0 && before == c.start) || has_nl(before, c.start) {
            start = c.start;
        }
        next = c.start;
    }
    start
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ModifierList]
    }

    fn node(&self, f: &KtFile, list: u32, out: &mut Sink) {
        let (public, internal) = public_internal(f, list);
        if !public && !internal {
            return;
        }
        let tree = f.tree;
        let Some(owner) = tree.parent_of(list) else { return };
        let Some(parent) = tree.parent_of(owner) else { return };
        let kind = tree.k(owner);

        if internal {
            // `visitDeclaration`, for every declaration that has a `containingClassOrObject`: a
            // member in a class body, a primary constructor, a parameter of a primary constructor.
            let class = match tree.k(parent) {
                K::ClassBody if kind != K::Error => tree.parent_of(parent),
                K::Class | K::ObjectDeclaration if kind == K::PrimaryConstructor => Some(parent),
                K::ValueParameterList if kind == K::ValueParameter => {
                    tree.parent_of(parent).filter(|&c| tree.k(c) == K::PrimaryConstructor).and_then(|c| tree.parent_of(c))
                }
                _ => None,
            };
            if let Some(class) = class.filter(|&c| matches!(tree.k(c), K::Class | K::ObjectDeclaration | K::EnumEntry)) {
                // `Entity.from(declaration)`: the declaration's start, comments bound to it included.
                // The parser binds no comment to a primary constructor, only doc comments to a
                // parameter, and doc or plain comments to a member (see `member_start`).
                let start = |f: &KtFile| match kind {
                    K::PrimaryConstructor => f.span(owner).0,
                    K::ValueParameter => start_with_doc(f, owner),
                    _ => member_start(f, owner),
                };
                if is_local_class(f, class) || f.has_modifier(class, Soft::Private) {
                    let msg = format!("The `internal` modifier on {} is redundant and should be removed.", psi_name(f, owner));
                    out.at(owner, start(f), msg);
                } else if matches!(kind, K::PrimaryConstructor | K::SecondaryConstructor)
                    && f.has_modifier(class, Soft::Internal)
                    && !f.has_annotation(owner, &[b"PublishedApi"])
                {
                    let msg = format!(
                        "The `internal` modifier on the constructor of {} is redundant because the class is already internal.",
                        psi_name(f, class)
                    );
                    out.at(owner, start(f), msg);
                }
            }
        }

        if public {
            // detekt visits every class inside the file's declarations, but only the functions and
            // properties *below* a top-level declaration: a top-level `public fun` or `public val`
            // is never reported. (In a script the one top-level declaration is the script itself,
            // so everything is below it.) Objects and type aliases are not looked at at all.
            // Explicit API mode, which turns all of this off, is a compiler flag lintel cannot see.
            match kind {
                K::Class | K::EnumEntry => {
                    let msg = format!(
                        "{} is explicitly marked as public. Public is the default visibility for classes. The public modifier is redundant.",
                        psi_name(f, owner)
                    );
                    out.name(f, owner, msg);
                }
                K::Fun | K::Property => {
                    if (tree.k(parent) != K::File || f.path.ends_with(".kts")) && !f.modifier_list_has(list, Soft::Override) {
                        let what = if kind == K::Fun { "Functions" } else { "Properties" };
                        let msg = format!(
                            "{} is explicitly marked as public. {what} are public by default so this modifier is redundant.",
                            psi_name(f, owner)
                        );
                        out.name(f, owner, msg);
                    }
                }
                _ => {}
            }
        }
    }
}
