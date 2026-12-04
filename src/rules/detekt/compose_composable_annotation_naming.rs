//! compose-rules' `ComposableAnnotationNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//!
//! This file also holds the helpers compose-rules shares between its rules
//! (`io.nlopez.compose.core.util`: what counts as a composable, a content emitter, a lambda type,
//! …), as `pub(crate)` functions the other `compose_*` rules use.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComposableAnnotationNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Composable annotations (e.g. tagged with `@ComposableTargetMarker`) should have the `Composable` suffix.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-composable-annotations-properly for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    // `visitClass`: every KtClass, enum entries included (they never carry `annotation`).
    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !f.has_modifier(n, Soft::Annotation) {
            return;
        }
        if !any_annotation(f, n, |e| contains(annotation_callee_text(f, e), b"ComposableTargetMarker")) {
            return;
        }
        // `nameAsSafeName`: a class without a name is `<no name provided>`, which is reported too.
        if !f.name(n).map_or(false, |name| name.ends_with(b"Composable")) {
            out.name(f, n, MSG);
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Shared helpers: compose-rules' io.nlopez.compose.core.util, as the detekt flavour runs them.
// ------------------------------------------------------------------------------------------------

pub(crate) fn contains(hay: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|w| w == needle)
}

/// A detekt option read as compose-rules' `DetektComposeKtConfig.getList` / `getSet` read it: a
/// YAML list as it is, or a string split at `,` and `;`, each part trimmed, empty parts dropped.
pub(crate) fn cfg_set(cfg: &RuleConfig, key: &str) -> Vec<String> {
    if !cfg.has(key) {
        return Vec::new();
    }
    let marker = "\u{0}<list>";
    let s = cfg.str(key, marker);
    if s != marker {
        return s.split([',', ';']).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    }
    cfg.list(key, &[])
}

pub(crate) fn in_set(set: &[String], name: &[u8]) -> bool {
    set.iter().any(|s| s.as_bytes() == name)
}

/// `KtAnnotationEntry.calleeExpression.text`: the annotation's type as written, type arguments
/// included (lintel keeps those beside the `TypeReference`, PSI inside it).
pub(crate) fn annotation_callee_text<'a>(f: &KtFile<'a>, entry: u32) -> &'a [u8] {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return b"" };
    let (s, mut e) = f.span(ty);
    if let Some(args) = f.tree.child(entry, K::TypeArgumentList) {
        e = e.max(f.span(args).1);
    }
    &f.src[s as usize..e as usize]
}

/// `KtAnnotated.annotationEntries` matched against a predicate: the entries of the node's own
/// modifier list, those inside `@[…]` groups included.
pub(crate) fn any_annotation(f: &KtFile, owner: u32, mut pred: impl FnMut(u32) -> bool) -> bool {
    let Some(list) = f.tree.child(owner, K::ModifierList) else { return false };
    for c in f.tree.children(list) {
        match f.tree.k(c) {
            K::AnnotationEntry => {
                if pred(c) {
                    return true;
                }
            }
            K::Annotation => {
                for e in f.tree.children(c) {
                    if f.tree.k(e) == K::AnnotationEntry && pred(e) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// `KtAnnotated.isComposable`: an annotation entry whose callee text is exactly `Composable`.
pub(crate) fn is_composable(f: &KtFile, owner: u32) -> bool {
    any_annotation(f, owner, |e| annotation_callee_text(f, e) == b"Composable")
}

/// A `KtFunction` that is `@Composable` (what `DetektRule` hands to `visitComposable`).
pub(crate) fn is_composable_function(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::Fun => is_composable(f, n) || annotated_wrappers(f, n).any(|a| wrapper_has_composable(f, a)),
        K::PrimaryConstructor | K::SecondaryConstructor => is_composable(f, n),
        _ => false,
    }
}

/// lintel parses `@A fun() {}` in expression position as `Annotated > Fun`, where the Kotlin
/// parser makes the annotations the function's own modifier list (and the function starts at the
/// first `@`). These are the `Annotated` nodes wrapping a function that way, innermost first.
fn annotated_wrappers<'a>(f: &'a KtFile, fun: u32) -> impl Iterator<Item = u32> + 'a {
    let mut cur = fun;
    std::iter::from_fn(move || {
        let p = f.tree.parent_of(cur)?;
        if f.tree.k(p) == K::Annotated && f.tree.last_child(p) == Some(cur) {
            cur = p;
            Some(p)
        } else {
            None
        }
    })
}

fn wrapper_has_composable(f: &KtFile, annotated: u32) -> bool {
    f.tree.children(annotated).any(|c| match f.tree.k(c) {
        K::AnnotationEntry => annotation_callee_text(f, c) == b"Composable",
        K::Annotation => f.tree.children(c).any(|e| f.tree.k(e) == K::AnnotationEntry && annotation_callee_text(f, e) == b"Composable"),
        _ => false,
    })
}

/// `Entity.atName(function)`: at the name, or, for an anonymous function, at its start (its
/// first annotation, see `annotated_wrappers`).
pub(crate) fn report_at_name(f: &KtFile, decl: u32, out: &mut Sink, msg: impl Into<String>) {
    if f.name_node(decl).is_some() || f.tree.k(decl) != K::Fun {
        out.name(f, decl, msg);
        return;
    }
    let start = annotated_wrappers(f, decl).last().map_or(f.span(decl).0, |a| f.span(a).0);
    out.at(decl, start, msg);
}

/// `KtFunction.name`: a function's name; a constructor's is its class's.
pub(crate) fn fun_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    match f.tree.k(n) {
        K::Fun => f.name(n),
        K::PrimaryConstructor | K::SecondaryConstructor => {
            let class = f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration, K::EnumEntry])?;
            f.name(class)
        }
        _ => None,
    }
}

/// `KtFunction.typeReference`: a named function's declared return type.
pub(crate) fn fun_type_reference(f: &KtFile, n: u32) -> Option<u32> {
    if f.tree.k(n) == K::Fun {
        return_type(f, n)
    } else {
        None
    }
}

/// `KtFunction.returnsValue`: a declared return type other than the text `Unit`.
pub(crate) fn returns_value(f: &KtFile, n: u32) -> bool {
    fun_type_reference(f, n).map_or(false, |t| f.text(t) != b"Unit")
}

/// `KtFunction.hasBlockBody()`: a named function without `=` (so also one without any body); a
/// constructor with a body.
pub(crate) fn has_block_body(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::Fun => f.own_token(n, T::Eq).is_none(),
        K::SecondaryConstructor => f.tree.child(n, K::Block).is_some(),
        _ => false,
    }
}

/// `KtFunction.bodyBlockExpression`.
pub(crate) fn fun_body_block(f: &KtFile, n: u32) -> Option<u32> {
    match f.tree.k(n) {
        K::Fun | K::SecondaryConstructor | K::FunctionLiteral => f.tree.child(n, K::Block),
        _ => None,
    }
}

/// `KtFunction.bodyExpression`.
pub(crate) fn fun_body_expression(f: &KtFile, n: u32) -> Option<u32> {
    match f.tree.k(n) {
        K::Fun => body_expression(f, n),
        K::SecondaryConstructor | K::FunctionLiteral => f.tree.child(n, K::Block),
        _ => None,
    }
}

pub(crate) fn has_receiver_type(f: &KtFile, n: u32) -> bool {
    f.tree.k(n) == K::Fun && receiver_type(f, n).is_some()
}

/// `KtCallExpression.calleeExpression`: the call's first child.
pub(crate) fn callee<'a>(f: &KtFile<'a>, call: u32) -> Option<u32> {
    let c = f.tree.first_child(call)?;
    if matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument | K::TypeArgumentList) {
        None
    } else {
        Some(c)
    }
}

pub(crate) fn callee_text<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    callee(f, call).map(|c| f.text(c))
}

/// `KtCallExpression.valueArguments`: the arguments in parentheses, then the trailing lambdas.
pub(crate) fn call_value_arguments<'a>(f: &'a KtFile, call: u32) -> impl Iterator<Item = u32> + 'a {
    value_args(f, call).chain(f.tree.children(call).filter(move |&c| f.tree.k(c) == K::LambdaArgument))
}

/// `KtValueArgument.getArgumentExpression()` (a lambda argument's is its expression, label or
/// annotations included).
pub(crate) fn argument_expression(f: &KtFile, arg: u32) -> Option<u32> {
    if f.tree.k(arg) == K::LambdaArgument {
        f.tree.first_child(arg)
    } else {
        arg_expression(f, arg)
    }
}

/// `KtLambdaArgument.getLambdaExpression()`: the lambda, through labels and annotations.
pub(crate) fn lambda_of_argument(f: &KtFile, arg: u32) -> Option<u32> {
    let mut e = f.tree.first_child(arg)?;
    loop {
        match f.tree.k(e) {
            K::Lambda => return Some(e),
            K::Labeled | K::Annotated => e = f.tree.last_child(e)?,
            _ => return None,
        }
    }
}

/// `KtLambdaExpression.bodyExpression`: the block of its function literal.
pub(crate) fn lambda_body(f: &KtFile, lambda: u32) -> Option<u32> {
    let lit = f.tree.child(lambda, K::FunctionLiteral)?;
    f.tree.child(lit, K::Block)
}

/// `KtDotQualifiedExpression.rootExpression`: the receiver at the start of a `.` chain.
pub(crate) fn dot_root(f: &KtFile, dq: u32) -> Option<u32> {
    let mut cur = f.tree.first_child(dq)?;
    while f.tree.k(cur) == K::DotQualified {
        cur = f.tree.first_child(cur)?;
    }
    Some(cur)
}

/// `KtValueArgument.isNamed()` with `getArgumentName().text == name`.
pub(crate) fn argument_named(f: &KtFile, arg: u32, name: &[u8]) -> bool {
    f.tree.k(arg) == K::ValueArgument && f.tree.child(arg, K::ValueArgumentName).map_or(false, |n| f.text(n) == name)
}

// --- Content emitters (core/util/Composables.kt) ------------------------------------------------

/// `ComposableEmittersList`, sorted.
const EMITTERS: &[&[u8]] = &[
    b"AssistChip",
    b"BasicTextField",
    b"BottomDrawer",
    b"BottomNavigation",
    b"BottomNavigationContent",
    b"BottomNavigationSurface",
    b"Box",
    b"Button",
    b"Canvas",
    b"Card",
    b"Checkbox",
    b"CircularProgressIndicator",
    b"ClickableText",
    b"Column",
    b"DatePickerDialog",
    b"Divider",
    b"DockedSearchBar",
    b"DropdownMenu",
    b"DropdownMenuItem",
    b"ElevatedAssistChip",
    b"ElevatedFilterChip",
    b"ElevatedSuggestionChip",
    b"ExposedDropdownMenuBox",
    b"ExtendedFloatingActionButton",
    b"FilterChip",
    b"FloatingActionButton",
    b"FlowColumn",
    b"FlowRow",
    b"HorizontalDivider",
    b"HorizontalPager",
    b"HorizontalPagerIndicator",
    b"Icon",
    b"IconButton",
    b"IconToggleButton",
    b"Image",
    b"InputChip",
    b"InputField",
    b"Layout",
    b"LazyColumn",
    b"LazyRow",
    b"LazyVerticalGrid",
    b"LeadingIconTab",
    b"LinearProgressIndicator",
    b"ListItem",
    b"ModalBottomSheet",
    b"ModalBottomSheetLayout",
    b"ModalDrawer",
    b"NavigationBar",
    b"NavigationBarItem",
    b"NavigationRail",
    b"NavigationRailItem",
    b"OutlinedButton",
    b"OutlinedTextField",
    b"PlainTooltip",
    b"RadioButton",
    b"RichTooltip",
    b"Row",
    b"Scaffold",
    b"ScrollableTabRow",
    b"SearchBar",
    b"Slider",
    b"SnackbarHost",
    b"Spacer",
    b"SuggestionChip",
    b"Surface",
    b"SwipeRefresh",
    b"SwipeRefreshIndicator",
    b"SwipeToDismiss",
    b"Switch",
    b"Tab",
    b"TabRow",
    b"Text",
    b"TextButton",
    b"TopAppBar",
    b"TopAppBarContent",
    b"TopAppBarSurface",
    b"VerticalDivider",
    b"VerticalPager",
    b"VerticalPagerIndicator",
    b"WebView",
];

/// `ComposableNonEmittersList`: composables that emit into their own window.
const NON_EMITTERS: &[&[u8]] = &[b"AlertDialog", b"DatePickerDialog", b"Dialog", b"DropdownMenu", b"ModalBottomSheet", b"ModalBottomSheetLayout", b"Popup"];

/// What a rule's `contentEmitters` / `contentEmittersDenylist` options add to compose-rules' lists.
#[derive(Default)]
pub(crate) struct Emitters {
    extra: Vec<String>,
    deny: Vec<String>,
}

impl Emitters {
    pub(crate) fn from_config(cfg: &RuleConfig) -> Emitters {
        Emitters { extra: cfg_set(cfg, "contentEmitters"), deny: cfg_set(cfg, "contentEmittersDenylist") }
    }

    /// `KtCallExpression.isInContentEmittersDenylist`.
    pub(crate) fn is_denylisted(&self, f: &KtFile, call: u32) -> bool {
        let Some(name) = callee_text(f, call) else { return false };
        NON_EMITTERS.contains(&name) || in_set(&self.deny, name)
    }

    /// `KtCallExpression.emitsContent`.
    pub(crate) fn call_emits_content(&self, f: &KtFile, call: u32) -> bool {
        let Some(name) = callee_text(f, call) else { return false };
        if NON_EMITTERS.contains(&name) || in_set(&self.deny, name) {
            return false;
        }
        EMITTERS.binary_search(&name).is_ok() || in_set(&self.extra, name) || contains_composables_with_modifiers(f, call)
    }

    /// `KtFunction.emitsContent`: a composable with a content-emitting call anywhere inside it,
    /// not looking inside denylisted calls.
    pub(crate) fn function_emits_content(&self, f: &KtFile, fun: u32) -> bool {
        if !is_composable_function(f, fun) {
            return false;
        }
        let mut n = fun + 1;
        let end = f.tree.end[fun as usize];
        while n < end {
            if f.tree.k(n) == K::Call {
                if self.is_denylisted(f, n) {
                    n = f.tree.end[n as usize];
                    continue;
                }
                if self.call_emits_content(f, n) {
                    return true;
                }
            }
            n += 1;
        }
        false
    }
}

/// A `modifier = …` argument, or an argument that is a `Modifier.…` chain.
fn contains_composables_with_modifiers(f: &KtFile, call: u32) -> bool {
    let mut chain = false;
    for arg in call_value_arguments(f, call) {
        if argument_named(f, arg, b"modifier") {
            return true;
        }
        if !chain {
            if let Some(e) = argument_expression(f, arg) {
                chain = f.tree.k(e) == K::DotQualified && dot_root(f, e).map_or(false, |r| f.text(r) == b"Modifier");
            }
        }
    }
    chain
}

// --- Modifiers (core/util/Modifiers.kt) ---------------------------------------------------------

/// `modifierTypeNames(config)`: `Modifier`, `GlanceModifier` and the `customModifiers` option.
pub(crate) fn is_modifier_type_name(custom: &[String], text: &[u8]) -> bool {
    text == b"Modifier" || text == b"GlanceModifier" || in_set(custom, text)
}

/// `KtCallableDeclaration.isModifier(config)`: the declared type's text is a modifier type.
pub(crate) fn is_modifier_param(f: &KtFile, param: u32, custom: &[String]) -> bool {
    declared_type(f, param).map_or(false, |t| is_modifier_type_name(custom, f.text(t)))
}

// --- Lambda types (core/util/Lambdas.kt) --------------------------------------------------------

/// `KtTypeReference.typeElement`.
pub(crate) fn type_element(f: &KtFile, typeref: u32) -> Option<u32> {
    f.tree
        .children(typeref)
        .find(|&c| matches!(f.tree.k(c), K::UserType | K::NullableType | K::FunctionType | K::DynamicType | K::IntersectionType))
}

/// `KtNullableType.innerType`.
fn nullable_inner(f: &KtFile, nt: u32) -> Option<u32> {
    f.tree
        .children(nt)
        .find(|&c| matches!(f.tree.k(c), K::UserType | K::NullableType | K::FunctionType | K::DynamicType | K::IntersectionType))
}

/// `KtUserType.referencedName`: its own last name, without backticks.
pub(crate) fn user_type_name<'a>(f: &KtFile<'a>, ut: u32) -> Option<&'a [u8]> {
    let r = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last()?;
    let t = f.text(r);
    Some(if t.len() >= 2 && t[0] == b'`' { &t[1..t.len() - 1] } else { t })
}

/// Names compose-rules treats as lambda types in a file (`KtFile.lambdaTypes`) and as
/// composable lambda types (`KtFile.composableLambdaTypes`).
pub(crate) struct LambdaTypes<'a> {
    pub lambda: Vec<&'a [u8]>,
    pub composable: Vec<&'a [u8]>,
}

impl<'a> LambdaTypes<'a> {
    /// No lambda types: for a question about a function type, which needs none.
    pub(crate) const EMPTY: LambdaTypes<'static> = LambdaTypes { lambda: Vec::new(), composable: Vec::new() };

    pub(crate) fn of(f: &KtFile<'a>, treat_as_lambda: &'a [String], treat_as_composable_lambda: &'a [String]) -> LambdaTypes<'a> {
        let mut lambda: Vec<&'a [u8]> = treat_as_lambda.iter().map(|s| s.as_bytes()).collect();
        let mut composable: Vec<&'a [u8]> = treat_as_composable_lambda.iter().map(|s| s.as_bytes()).collect();
        // Type aliases are added one by one, in the breadth-first order of
        // `findAllChildrenByClass`, each checked against the names added before it.
        let mut aliases: Vec<(u32, u32)> = Vec::new();
        for n in 0..f.tree.len() {
            match f.tree.k(n) {
                K::Class if is_interface(f, n) && f.tree.child(n, K::ModifierList).map_or(false, |l| f.own_token(l, T::Fun).is_some()) => {
                    let Some(name) = f.name(n) else { continue };
                    lambda.push(name);
                    // The first function without a body (the SAM) is @Composable.
                    let sam = members(f, n).find(|&m| f.tree.k(m) == K::Fun && body_expression(f, m).is_none());
                    if sam.map_or(false, |m| is_composable(f, m)) {
                        composable.push(name);
                    }
                }
                K::TypeAlias => aliases.push(bfs_key(f, n)),
                _ => {}
            }
        }
        aliases.sort_unstable();
        for &(_, a) in &aliases {
            let (Some(name), Some(tr)) = (f.name(a), f.tree.child(a, K::TypeReference)) else { continue };
            if is_lambda(f, tr, &lambda) {
                lambda.push(name);
            }
        }
        for &(_, a) in &aliases {
            let (Some(name), Some(tr)) = (f.name(a), f.tree.child(a, K::TypeReference)) else { continue };
            let yes = match type_element(f, tr) {
                None => false,
                Some(el) => match f.tree.k(el) {
                    K::FunctionType => is_composable(f, tr),
                    // `innerType?.name` is always null (a type element has no name), so only the
                    // first half of compose-rules' condition can hold.
                    K::NullableType => is_composable(f, tr) && nullable_inner(f, el).map_or(false, |i| f.tree.k(i) == K::FunctionType),
                    K::UserType => user_type_name(f, el).map_or(false, |r| composable.contains(&r)),
                    _ => false,
                },
            };
            if yes {
                composable.push(name);
            }
        }
        LambdaTypes { lambda, composable }
    }
}

/// `KtTypeElement.isLambda(treatAsLambdaTypes)`.
pub(crate) fn is_lambda_element(f: &KtFile, el: u32, set: &[&[u8]]) -> bool {
    match f.tree.k(el) {
        K::FunctionType => true,
        K::NullableType => nullable_inner(f, el).map_or(false, |i| is_lambda_element(f, i, set)),
        K::UserType => user_type_name(f, el).map_or(false, |r| set.contains(&r)),
        _ => false,
    }
}

/// `KtTypeReference.isLambda(treatAsLambdaTypes)`.
pub(crate) fn is_lambda(f: &KtFile, typeref: u32, set: &[&[u8]]) -> bool {
    type_element(f, typeref).map_or(false, |el| is_lambda_element(f, el, set))
}

/// `KtTypeReference.isComposableLambda`.
pub(crate) fn is_composable_lambda(f: &KtFile, typeref: u32, lt: &LambdaTypes) -> bool {
    let Some(el) = type_element(f, typeref) else { return false };
    match f.tree.k(el) {
        K::FunctionType => is_composable(f, typeref),
        K::NullableType => {
            (is_composable(f, typeref) && is_lambda_element(f, el, &lt.lambda))
                || nullable_inner(f, el).map_or(false, |i| f.tree.k(i) == K::UserType && user_type_name(f, i).map_or(false, |r| lt.composable.contains(&r)))
        }
        K::UserType => {
            let r = user_type_name(f, el);
            (is_composable(f, typeref) && r.map_or(false, |r| lt.lambda.contains(&r))) || r.map_or(false, |r| lt.composable.contains(&r))
        }
        _ => false,
    }
}

/// `KtTypeReference.isComposableUiEmitterLambda`: as `isComposableLambda`, but a function type
/// must also return `Unit` (as written).
pub(crate) fn is_composable_ui_emitter_lambda(f: &KtFile, typeref: u32, lt: &LambdaTypes) -> bool {
    let Some(el) = type_element(f, typeref) else { return false };
    if f.tree.k(el) == K::FunctionType {
        return is_composable(f, typeref) && function_type_returns_unit(f, el);
    }
    is_composable_lambda(f, typeref, lt)
}

fn function_type_returns_unit(f: &KtFile, ft: u32) -> bool {
    f.tree.last_child(ft).map_or(false, |r| f.tree.k(r) == K::TypeReference && f.text(r) == b"Unit")
}

/// `KtParameter.hasDefaultValue()`.
pub(crate) fn has_default_value(f: &KtFile, param: u32) -> bool {
    f.own_token(param, T::Eq).is_some()
}

/// `KtParameter.defaultValue`.
pub(crate) fn default_value(f: &KtFile, param: u32) -> Option<u32> {
    let eq = f.own_token(param, T::Eq)?;
    f.tree.children(param).find(|&c| f.tree.tok_start[c as usize] > eq && is_expression(f.tree.k(c)))
}

// --- Shadowing (core/util/KtCallExpressions.kt) -------------------------------------------------

/// `KtCallExpression.findShadowingRedeclarations(name, stopAt).any()`: walking back from the call
/// (itself and its earlier siblings, then its parent and the parent's earlier siblings, …, until
/// `stop`), whether some `KtDeclarationWithInitializer` (a property, or a destructuring
/// declaration's entries) declares `name`. Which comes first does not matter for `any()`.
pub(crate) fn is_shadowed(f: &KtFile, call: u32, name: &[u8], stop: u32) -> bool {
    let mut cur = call;
    loop {
        if cur == stop {
            return false;
        }
        if declares(f, cur, name) {
            return true;
        }
        let Some(parent) = f.tree.parent_of(cur) else { return false };
        for c in f.tree.children(parent) {
            if c >= cur {
                break;
            }
            if c == stop {
                return false;
            }
            if declares(f, c, name) {
                return true;
            }
        }
        cur = parent;
    }
}

fn declares(f: &KtFile, n: u32, name: &[u8]) -> bool {
    match f.tree.k(n) {
        K::Property => f.name(n) == Some(name),
        K::DestructuringDeclaration => f.tree.children(n).any(|e| f.tree.k(e) == K::DestructuringEntry && f.name(e) == Some(name)),
        _ => false,
    }
}

// --- Declarations -------------------------------------------------------------------------------

/// `KtPsiUtil.isLocal(declaration)`, for classes, objects and functions.
pub(crate) fn is_local_declaration(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let non_local_callable = match tree.k(decl) {
        K::Property => !is_local(f, decl),
        K::Fun => matches!(tree.parent_of(decl).map(|p| tree.k(p)), Some(K::File) | Some(K::ClassBody)),
        K::PrimaryConstructor | K::SecondaryConstructor => true,
        _ => false,
    };
    let mut cur = tree.parent_of(decl);
    while let Some(c) = cur {
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        match tree.k(c) {
            K::File => return false,
            K::ClassInitializer => return true,
            K::Property | K::Fun | K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral => {
                if pk == Some(K::File) {
                    return true;
                }
                if pk == Some(K::ClassBody) && !is_member_of_object_expression(f, c) {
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
                let gp = parent.and_then(|p| tree.parent_of(p));
                if let Some(gp) = gp {
                    if matches!(tree.k(gp), K::Class | K::ObjectDeclaration | K::EnumEntry) && tree.parent_of(gp).map(|x| tree.k(x)) != Some(K::ObjectLiteral) {
                        return true;
                    }
                }
            }
            _ => {}
        }
        cur = parent;
    }
    false
}

fn is_member_of_object_expression(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let Some(body) = tree.parent_of(decl) else { return false };
    if tree.k(body) != K::ClassBody {
        return false;
    }
    let Some(obj) = tree.parent_of(body) else { return false };
    tree.k(obj) == K::ObjectDeclaration && tree.parent_of(obj).map(|p| tree.k(p)) == Some(K::ObjectLiteral)
}

/// `KtModifierListOwner.visibilityModifierType()`: the visibility keyword written, if any
/// (`private`, `public`, `protected`, `internal`, checked in that order).
pub(crate) fn visibility_modifier(f: &KtFile, decl: u32) -> Soft {
    for v in [Soft::Private, Soft::Public, Soft::Protected, Soft::Internal] {
        if f.has_modifier(decl, v) {
            return v;
        }
    }
    Soft::None
}

/// A value parameter's PSI text: the Kotlin parser binds the last doc comment before a
/// parameter to it (and no plain comment), so its text starts there.
pub(crate) fn param_text<'a>(f: &KtFile<'a>, param: u32) -> &'a [u8] {
    let (mut s, e) = f.span(param);
    let t = f.tree.tok_start[param as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < s);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    if let Some(c) = comments[lo..hi].iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        s = c.start;
    }
    &f.src[s as usize..e as usize]
}

/// Kotlin's `String.trimIndent()`. compose-rules interpolates into a raw string and trims it
/// afterwards, so text spliced in that spans lines (a parameter's) takes part: its lines lose the
/// common indent too, and lines of the template keep what is left of theirs.
pub(crate) fn trim_indent(raw: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    let b = raw.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\n' => {
                lines.push(&raw[start..i]);
                start = i + 1;
            }
            b'\r' => {
                lines.push(&raw[start..i]);
                if i + 1 < b.len() && b[i + 1] == b'\n' {
                    i += 1;
                }
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    lines.push(&raw[start..]);
    let blank = |l: &str| l.chars().all(java::kotlin_is_whitespace);
    let indent = |l: &str| l.chars().position(|c| !java::kotlin_is_whitespace(c)).unwrap_or(l.chars().count());
    let min = lines.iter().filter(|l| !blank(l)).map(|l| indent(l)).min().unwrap_or(0);
    let last = lines.len() - 1;
    let mut out: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if (i == 0 || i == last) && blank(l) {
            continue;
        }
        // `drop(min)` counts UTF-16 units.
        let mut dropped = 0;
        let mut at = l.len();
        for (bi, c) in l.char_indices() {
            if dropped >= min {
                at = bi;
                break;
            }
            dropped += c.len_utf16();
        }
        if dropped < min {
            at = l.len();
        }
        out.push(l[at..].to_string());
    }
    out.join("\n")
}

/// `KtProperty.declaresCompositionLocal`: a `val` initialized by a call to
/// `staticCompositionLocalOf`, `compositionLocalOf` or `compositionLocalWithComputedDefaultOf`.
pub(crate) fn declares_composition_local(f: &KtFile, prop: u32) -> bool {
    if f.own_token(prop, T::Var).is_some() {
        return false;
    }
    let Some(init) = initializer(f, prop) else { return false };
    if f.tree.k(init) != K::Call {
        return false;
    }
    // `referenceExpression()`: the callee, if it is a reference (only a simple name can match).
    callee(f, init).map_or(false, |c| {
        f.tree.k(c) == K::NameRef && matches!(f.text(c), b"staticCompositionLocalOf" | b"compositionLocalOf" | b"compositionLocalWithComputedDefaultOf")
    })
}

/// Kotlin's scope functions, as compose-rules lists them (`KotlinScopeFunctions`).
pub(crate) fn is_scope_function(name: &[u8]) -> bool {
    matches!(name, b"with" | b"apply" | b"run" | b"also" | b"let")
}

/// The expression a `Then` / `Else` / `Body` container holds.
pub(crate) fn contained(f: &KtFile, parent: u32, kind: K) -> Option<u32> {
    let c = f.tree.child(parent, kind)?;
    f.tree.first_child(c).filter(|&e| is_expression(f.tree.k(e)))
}

/// `KtWhenEntry.expression`: its first expression child (conditions are not expressions).
pub(crate) fn when_entry_expression(f: &KtFile, entry: u32) -> Option<u32> {
    f.tree.children(entry).find(|&c| is_expression(f.tree.k(c)))
}

/// The breadth-first order of `findAllChildrenByClass`: by depth, then by position.
pub(crate) fn bfs_key(f: &KtFile, n: u32) -> (u32, u32) {
    let mut d = 0;
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        d += 1;
        cur = p;
    }
    (d, n)
}
