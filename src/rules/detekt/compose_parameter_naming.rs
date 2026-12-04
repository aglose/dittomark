//! compose-rules' `ParameterNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Options the rule reads all the same (ComposeKtConfig): `allowedLambdaParameterNames`,
//! `treatAsLambda` (lists, or one string split at `,` and `;`).
//!
//! This file also holds the compose-rules helpers (io.nlopez.compose.core.util) that the other
//! rules of batch compose-3 use, as `pub(crate)` functions: what a composable is, annotation
//! callees, previews, `isPublic`/`isLocal`, `Entity.atName`, lambda types and the option lists.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ParameterNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

// ---------------------------------------------------------------------------------------------
// Shared compose-rules helpers.
// ---------------------------------------------------------------------------------------------

/// The node kinds that are a `KtFunction` compose-rules' `DetektRule.visitKtElement` can see as a
/// composable: a named or anonymous `fun` and the constructors. (`KtFunctionLiteral` is a
/// `KtFunction` too, but it has no modifier list, so it is never `isComposable`.)
#[inline]
pub(crate) fn is_function_kind(k: K) -> bool {
    matches!(k, K::Fun | K::PrimaryConstructor | K::SecondaryConstructor)
}

/// The outermost of the `Annotated` expressions that wrap a function in expression position
/// (`@A @B fun() {}`). lintel builds `Annotated > Annotated > Fun` there, while the Kotlin parser
/// reads the annotations as the function's own modifier list (`parsePrefixExpression` first tries
/// `parseLocalDeclaration`, which succeeds for `fun`), so for PSI they are the function's.
pub(crate) fn annotated_wrapper(f: &KtFile, owner: u32) -> Option<u32> {
    if f.tree.k(owner) != K::Fun {
        return None;
    }
    let mut top = None;
    let mut cur = owner;
    while let Some(p) = f.tree.parent_of(cur).filter(|&p| f.tree.k(p) == K::Annotated && f.tree.last_child(p) == Some(cur)) {
        top = Some(p);
        cur = p;
    }
    top
}

/// The annotation entries among a modifier list's (or an `Annotated`'s) direct children, those
/// inside `@[…]` groups included.
fn entries_of<'a>(f: &'a KtFile, list: u32) -> impl Iterator<Item = u32> + 'a {
    f.tree.children(list).flat_map(move |c| {
        let (direct, group) = match f.tree.k(c) {
            K::AnnotationEntry => (Some(c), None),
            K::Annotation => (None, Some(c)),
            _ => (None, None),
        };
        direct.into_iter().chain(group.into_iter().flat_map(move |g| f.tree.children(g).filter(move |&e| f.tree.k(e) == K::AnnotationEntry)))
    })
}

/// `KtAnnotated.annotationEntries`: the entries of the modifier list, those inside `@[…]` groups
/// included, in source order (not entries nested inside annotation arguments); for a function
/// in expression position, the annotations before it too (see `annotated_wrapper`).
pub(crate) fn annotation_entries<'a>(f: &'a KtFile, owner: u32) -> impl Iterator<Item = u32> + 'a {
    let mut wrappers = Vec::new();
    if let Some(top) = annotated_wrapper(f, owner) {
        let mut cur = top;
        while cur != owner {
            wrappers.push(cur);
            match f.tree.last_child(cur) {
                Some(c) => cur = c,
                None => break,
            }
        }
    }
    let own = f.tree.child(owner, K::ModifierList);
    wrappers.into_iter().chain(own).flat_map(move |l| entries_of(f, l))
}

/// `KtAnnotationEntry.calleeExpression?.text`: the annotation's type as written, its type
/// arguments included (in PSI they are inside the callee's type reference; here they are a
/// sibling `TypeArgumentList`).
pub(crate) fn annotation_callee_text<'a>(f: &KtFile<'a>, entry: u32) -> &'a [u8] {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return b"" };
    let (start, mut end) = f.span(ty);
    if let Some(args) = f.tree.child(entry, K::TypeArgumentList) {
        if args > ty {
            end = f.span(args).1;
        }
    }
    &f.src[start as usize..end as usize]
}

/// `KtAnnotated.isComposable`: an annotation whose callee text is exactly `Composable`.
pub(crate) fn is_composable(f: &KtFile, owner: u32) -> bool {
    annotation_entries(f, owner).any(|e| annotation_callee_text(f, e) == b"Composable")
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay.windows(needle.len()).any(|w| w == needle)
}

/// `KtAnnotated.isPreview`: an annotation whose callee text contains `Preview`.
pub(crate) fn is_preview(f: &KtFile, owner: u32) -> bool {
    annotation_entries(f, owner).any(|e| contains(annotation_callee_text(f, e), b"Preview"))
}

/// `KtAnnotated.hasPreviewWrapper`: an annotation whose callee text contains `PreviewWrapper`.
pub(crate) fn has_preview_wrapper(f: &KtFile, owner: u32) -> bool {
    annotation_entries(f, owner).any(|e| contains(annotation_callee_text(f, e), b"PreviewWrapper"))
}

/// A function `visitComposable` is called for.
#[inline]
pub(crate) fn is_composable_function(f: &KtFile, n: u32) -> bool {
    is_function_kind(f.tree.k(n)) && is_composable(f, n)
}

/// compose-rules' detekt emitter reports a `KtNamedDeclaration` with `Entity.atName`: at its name
/// identifier, or, when it has none (a constructor, an anonymous function), at the element
/// itself. A primary constructor binds no comment; the others start at their bound comments.
pub(crate) fn report_at_name(f: &KtFile, decl: u32, out: &mut Sink, msg: String) {
    let off = match f.name_node(decl) {
        Some(nm) => f.span(nm).0,
        None if f.tree.k(decl) == K::PrimaryConstructor => f.span(decl).0,
        None => {
            // A function without a name is an anonymous function, which binds the comments
            // before it as any declaration does, unless the element around it starts at the
            // same token (a value argument, the left side of a binary expression…): PsiBuilder
            // places that outer element after the comments first, and an inner element cannot
            // start before it. A lambda's block is not such an element: in PSI it starts right
            // after `{` (PRECEDING_ALL_BINDER), here at its first statement.
            let top = annotated_wrapper(f, decl).unwrap_or(decl);
            let start = f.span(top).0;
            match f.tree.parent_of(top) {
                Some(p) if f.tree.k(p) != K::Block && f.span(p).0 == start => start,
                _ => psi_start(f, top),
            }
        }
    };
    out.at(decl, off, msg);
}

/// `KtNamedDeclaration.nameAsSafeName.asString()` for a function: its name, a constructor's
/// class name, or `<no name provided>`.
pub(crate) fn safe_name<'a>(f: &KtFile<'a>, decl: u32) -> &'a [u8] {
    let named = match f.tree.k(decl) {
        K::PrimaryConstructor | K::SecondaryConstructor => {
            f.tree.ancestor(decl, &[K::Class, K::ObjectDeclaration]).and_then(|c| f.name(c))
        }
        _ => f.name(decl),
    };
    named.unwrap_or(b"<no name provided>")
}

/// `KtNamedFunction.isLocal` / `KtConstructor.isLocal` (always false).
fn function_is_local(f: &KtFile, decl: u32) -> bool {
    if f.tree.k(decl) != K::Fun {
        return false;
    }
    !matches!(f.tree.parent_of(decl).map(|p| f.tree.k(p)), None | Some(K::File) | Some(K::ClassBody))
}

/// `KtPsiUtil.isLocal(declaration)` for a function or constructor, i.e.
/// `getEnclosingElementForLocalDeclaration(declaration, true) != null`, walked as the compiler
/// walks it (read from its bytecode): a member of a local class, or of an object literal that is
/// inside a function or a property initializer, is local too.
pub(crate) fn is_local_declaration(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let non_local_callable = !function_is_local(f, decl);
    let mut current = tree.parent_of(decl);
    while let Some(cur) = current {
        let ck = tree.k(cur);
        if ck == K::File {
            return false;
        }
        let parent = tree.parent_of(cur);
        let pk = parent.map(|p| tree.k(p));
        match ck {
            K::ClassInitializer => return true,
            K::Property | K::Fun | K::PrimaryConstructor | K::SecondaryConstructor => {
                if pk == Some(K::File) {
                    return true;
                }
                if pk == Some(K::ClassBody) && !is_member_of_object_expression(f, cur) {
                    return true;
                }
            }
            K::ValueParameter => return true,
            K::ValueArgument | K::LambdaArgument if !non_local_callable => return true,
            K::Block => {
                if !non_local_callable || pk != Some(K::FunctionLiteral) {
                    return true;
                }
            }
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                let owner = parent.and_then(|p| tree.parent_of(p));
                if let Some(o) = owner {
                    if matches!(tree.k(o), K::Class | K::ObjectDeclaration)
                        && tree.parent_of(o).map(|g| tree.k(g)) != Some(K::ObjectLiteral)
                    {
                        return true;
                    }
                }
            }
            _ => {}
        }
        current = parent;
    }
    false
}

fn is_member_of_object_expression(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let Some(body) = tree.parent_of(decl).filter(|&b| tree.k(b) == K::ClassBody) else { return false };
    let Some(obj) = tree.parent_of(body).filter(|&o| tree.k(o) == K::ObjectDeclaration) else { return false };
    tree.parent_of(obj).map(|p| tree.k(p)) == Some(K::ObjectLiteral)
}

/// `org.jetbrains.kotlin.psi.psiUtil.isPublic`: not local, and no visibility modifier other
/// than `public` (the compiler takes the first of private, public, protected, internal found).
pub(crate) fn is_public(f: &KtFile, decl: u32) -> bool {
    if is_local_declaration(f, decl) {
        return false;
    }
    for m in [Soft::Private, Soft::Public, Soft::Protected, Soft::Internal] {
        if f.has_modifier(decl, m) {
            return m == Soft::Public;
        }
    }
    true
}

/// compose-rules' `KtFunction.definedInInterface`.
pub(crate) fn defined_in_interface(f: &KtFile, fun: u32) -> bool {
    let tree = f.tree;
    let Some(body) = tree.parent_of(fun).filter(|&b| tree.k(b) == K::ClassBody) else { return false };
    let Some(class) = tree.parent_of(body).filter(|&c| tree.k(c) == K::Class) else { return false };
    is_interface(f, class)
}

/// `KtCallExpression.calleeExpression?.text`.
#[inline]
pub(crate) fn callee_text<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let c = f.tree.first_child(call)?;
    if matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument | K::TypeArgumentList) {
        return None;
    }
    Some(f.text(c))
}

/// `KtSimpleNameExpression.getReferencedName()`: the identifier without backticks.
#[inline]
pub(crate) fn unquote(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// `KtTypeReference.typeElement`: the type element of a type reference (after its modifier list).
pub(crate) fn type_element(f: &KtFile, typeref: u32) -> Option<u32> {
    f.tree.children(typeref).find(|&c| {
        matches!(f.tree.k(c), K::UserType | K::NullableType | K::FunctionType | K::DynamicType | K::IntersectionType)
    })
}

/// `KtNullableType.innerType`.
fn inner_type(f: &KtFile, nullable: u32) -> Option<u32> {
    f.tree.children(nullable).find(|&c| {
        matches!(f.tree.k(c), K::UserType | K::NullableType | K::FunctionType | K::DynamicType | K::IntersectionType)
    })
}

/// `KtUserType.referencedName`: the type's own name, not its qualifier's, without backticks.
pub(crate) fn user_type_name<'a>(f: &KtFile<'a>, user_type: u32) -> Option<&'a [u8]> {
    f.tree.children(user_type).find(|&c| f.tree.k(c) == K::NameRef).map(|n| unquote(f.text(n)))
}

/// compose-rules' `KtTypeElement.isLambda(KtFile.lambdaTypes(config))`: a function type, a
/// nullable one, or a user type named in the file's lambda types (the `treatAsLambda` option,
/// the file's `fun interface`s, and its type aliases of lambda types).
pub(crate) fn is_lambda(f: &KtFile, elem: u32, treat_as_lambda: &[String]) -> bool {
    is_lambda_before(f, elem, treat_as_lambda, None)
}

/// A position in the order `findAllChildrenByClass` (a breadth-first walk) meets nodes: by depth,
/// then in source order. lintel's depths are PSI's for type aliases (file, class body, block).
type BfsPos = (u32, u32);

fn bfs_pos(f: &KtFile, n: u32) -> BfsPos {
    let mut depth = 0;
    let mut cur = f.tree.parent_of(n);
    while let Some(c) = cur {
        depth += 1;
        cur = f.tree.parent_of(c);
    }
    (depth, n)
}

fn is_lambda_before(f: &KtFile, elem: u32, treat_as_lambda: &[String], before: Option<BfsPos>) -> bool {
    match f.tree.k(elem) {
        K::FunctionType => true,
        K::NullableType => inner_type(f, elem).map_or(false, |i| is_lambda_before(f, i, treat_as_lambda, before)),
        K::UserType => match user_type_name(f, elem) {
            Some(name) => in_lambda_types(f, name, treat_as_lambda, before),
            None => false,
        },
        _ => false,
    }
}

/// Whether `name` is in `KtFile.lambdaTypes`, as the set stood when the type alias at `before`
/// was looked at (`None`: the whole set). `buildSet` adds the configured names, then every
/// `fun interface` of the file, then the type aliases whose type is a lambda by the set built
/// so far, in the breadth-first order `findAllChildrenByClass` meets them.
fn in_lambda_types(f: &KtFile, name: &[u8], treat_as_lambda: &[String], before: Option<BfsPos>) -> bool {
    if treat_as_lambda.iter().any(|t| t.as_bytes() == name) {
        return true;
    }
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) == K::Class && f.name(n) == Some(name) && is_interface(f, n) {
            if let Some(ml) = tree.child(n, K::ModifierList) {
                if f.own_token(ml, T::Fun).is_some() {
                    return true;
                }
            }
        }
    }
    for n in 0..tree.len() {
        if tree.k(n) != K::TypeAlias || f.name(n) != Some(name) {
            continue;
        }
        let pos = bfs_pos(f, n);
        if before.map_or(false, |b| pos >= b) {
            continue;
        }
        let elem = tree.child(n, K::TypeReference).and_then(|t| type_element(f, t));
        if elem.map_or(false, |e| is_lambda_before(f, e, treat_as_lambda, Some(pos))) {
            return true;
        }
    }
    false
}

/// `ComposeKtConfig.getSet` / `getList` of the detekt flavour: a YAML list as is, or one string
/// split at `,` and `;`, trimmed, without empty parts; absent, empty.
pub(crate) fn config_list(cfg: &RuleConfig, key: &str) -> Vec<String> {
    if !cfg.has(key) {
        return Vec::new();
    }
    const NOT_A_STRING: &str = "\u{0}";
    let s = cfg.str(key, NOT_A_STRING);
    if s != NOT_A_STRING {
        return s.split([',', ';']).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    }
    cfg.list(key, &[])
}

/// Java's `.` (no `DOTALL`): any character but a line terminator.
#[inline]
pub(crate) fn is_java_line_terminator(b: u8, rest: &[u8]) -> bool {
    // \n, \r, and the UTF-8 encodings of U+0085, U+2028, U+2029.
    match b {
        b'\n' | b'\r' => true,
        0xC2 => rest.first() == Some(&0x85),
        0xE2 => rest.first() == Some(&0x80) && matches!(rest.get(1), Some(&0xA8) | Some(&0xA9)),
        _ => false,
    }
}

/// Whether `s` has no line terminator (so that Java's `.*` can span all of it).
pub(crate) fn no_line_terminator(s: &[u8]) -> bool {
    s.iter().enumerate().all(|(i, &b)| !is_java_line_terminator(b, &s[i + 1..]))
}

/// `text.matches("Prefix<.*>\\??")`: `Prefix<`, any text without a line terminator, `>`, and an
/// optional `?`.
pub(crate) fn matches_generic(text: &[u8], prefix: &[u8]) -> bool {
    if text.len() < prefix.len() + 2 || !text.starts_with(prefix) || text[prefix.len()] != b'<' {
        return false;
    }
    let body = &text[prefix.len() + 1..];
    let inner = if body.ends_with(b">?") {
        &body[..body.len() - 2]
    } else if body.ends_with(b">") {
        &body[..body.len() - 1]
    } else {
        return false;
    };
    // With `>?` at the end, `.*` may also end at an inner `>` only if `?` follows it, which is
    // the same split; with `>` at the end there is one split. Either way `.*` is `inner`.
    no_line_terminator(inner)
}

// ---------------------------------------------------------------------------------------------
// The rule.
// ---------------------------------------------------------------------------------------------

const IRREGULAR_VERBS_IN_PAST_TENSE: &[&[u8]] = &[
    b"Arose", b"Arisen", b"Ate", b"Awoke", b"Awoken", b"Beaten", b"Became", b"Been", b"Began", b"Begun", b"Bent", b"Bit",
    b"Bitten", b"Bled", b"Blew", b"Blown", b"Bore", b"Borne", b"Bought", b"Bound", b"Bred", b"Broke", b"Broken",
    b"Brought", b"Built", b"Burnt", b"Burst", b"Came", b"Caught", b"Chose", b"Chosen", b"Clung", b"Crept", b"Dealt",
    b"Did", b"Done", b"Drank", b"Drawn", b"Dreamt", b"Drew", b"Driven", b"Drove", b"Drunk", b"Eaten", b"Fallen", b"Fed",
    b"Felt", b"Fled", b"Flew", b"Flown", b"Forbade", b"Forbidden", b"Forgave", b"Forgiven", b"Forgot", b"Forgotten",
    b"Fought", b"Found", b"Froze", b"Frozen", b"Gave", b"Given", b"Gone", b"Got", b"Gotten", b"Grew", b"Grown", b"Had",
    b"Heard", b"Held", b"Hid", b"Hidden", b"Hung", b"Kept", b"Knew", b"Known", b"Laid", b"Lain", b"Lay", b"Led",
    // "Left" is left out by the original (an adjective as often as a verb).
    b"Lent", b"Lit", b"Lost", b"Made", b"Meant", b"Met", b"Paid", b"Ran", b"Rang", b"Ridden", b"Risen", b"Rode",
    b"Rose", b"Rung", b"Said", b"Sang", b"Sank", b"Sat", b"Saw", b"Seen", b"Sent", b"Shaken", b"Shone", b"Shook",
    b"Shot", b"Showed", b"Shown", b"Shrank", b"Shrunk", b"Slept", b"Slid", b"Sold", b"Sought", b"Spent", b"Spoke",
    b"Spoken", b"Sprang", b"Sprung", b"Spun", b"Stole", b"Stolen", b"Stood", b"Struck", b"Stuck", b"Stung", b"Sung",
    b"Sunk", b"Swam", b"Swept", b"Swore", b"Sworn", b"Swum", b"Swung", b"Taken", b"Taught", b"Thought", b"Threw",
    b"Thrown", b"Told", b"Took", b"Tore", b"Torn", b"Understood", b"Was", b"Went", b"Were", b"Woke", b"Woken", b"Won",
    b"Wore", b"Worn", b"Wound", b"Written", b"Wrote",
];

const VERBS_PRESENT_TENSE_ENDING_IN_ED: &[&[u8]] = &[
    b"Bed", b"Bleed", b"Embed", b"Exceed", b"Feed", b"Heed", b"Need", b"Proceed", b"Seed", b"Shed", b"Shred", b"Sled",
    b"Speed", b"Succeed", b"Wed", b"Weed",
];

const EXCEPTIONS_IN_COMPOSE: &[&[u8]] = &[b"onFocusChanged", b"onPlaced", b"onValueChangeFinished", b"onDone"];

const LAMBDA_PARAMETERS_IN_PRESENT_TENSE: &str = "Lambda parameters in a composable function should be in present tense, not past tense.\n\
Examples: `onClick` and not `onClicked`, `onTextChange` and not `onTextChanged`, etc.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-parameters-properly for more information.";

/// The original's `isPastTense` (case-sensitive suffixes: the verb lists are capitalized, `ed`
/// is not).
fn is_past_tense(name: &[u8]) -> bool {
    !VERBS_PRESENT_TENSE_ENDING_IN_ED.iter().any(|v| name.ends_with(v))
        && (name.ends_with(b"ed") || IRREGULAR_VERBS_IN_PAST_TENSE.iter().any(|v| name.ends_with(v)))
}

pub struct Rule {
    allowed: Vec<String>,
    treat_as_lambda: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed: Vec::new(), treat_as_lambda: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed = config_list(cfg, "allowedLambdaParameterNames");
        self.treat_as_lambda = config_list(cfg, "treatAsLambda");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable(f, n) {
            return;
        }
        for p in value_params(f, n) {
            let Some(name) = f.name(p) else { continue };
            // The cheap tests first; the original filters lambdas first, which decides nothing.
            if !name.starts_with(b"on")
                || self.allowed.iter().any(|a| a.as_bytes() == name)
                || EXCEPTIONS_IN_COMPOSE.contains(&name)
                || !is_past_tense(name)
            {
                continue;
            }
            let elem = f.tree.child(p, K::TypeReference).and_then(|t| type_element(f, t));
            if elem.map_or(false, |e| is_lambda(f, e, &self.treat_as_lambda)) {
                report_at_name(f, p, out, LAMBDA_PARAMETERS_IN_PRESENT_TENSE.to_string());
            }
        }
    }
}
