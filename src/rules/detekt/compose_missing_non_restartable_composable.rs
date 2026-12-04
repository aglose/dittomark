//! compose-rules' `MissingNonRestartableComposable` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   ignoresPreviews: true
//!
//! This rule is `RequiresAnalysisApi` in the detekt flavour (rules/detekt/.../
//! MissingNonRestartableComposableCheck.kt): it asks the Analysis API whether the function and
//! the call it delegates to return `Unit`, are `@Composable` symbols and have no ineligible
//! contract. detekt's command line runs in `--analysis-mode light` unless told otherwise, and in
//! light mode it does not run rules that require the Analysis API at all, so the rule reports
//! nothing; that is what lintel reproduces (measured: the upstream test cases report under
//! `--analysis-mode full` and not under the default).
//!
//! The file also holds the helpers compose-rules shares between its rules
//! (rules/common/src/main/kotlin/io/nlopez/compose/core/util/), as `pub(crate)` functions used by
//! the other Compose rule files: what counts as a composable, a preview, a modifier parameter, a
//! content emitter, and how modifier names and their aliases are followed through a body.

use crate::rules::prelude::*;

/// Off: detekt runs this rule only in full analysis mode (it needs the Analysis API to resolve
/// calls); in the default light mode it reports nothing. Its logic is kept for when lintel can.
pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "MissingNonRestartableComposable",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }
    // Runs only under `--analysis-mode full`, which lintel does not model: nothing to report.
}

// ---------------------------------------------------------------------------------------------
// Shared compose-rules helpers.
// ---------------------------------------------------------------------------------------------

/// `DetektComposeKtConfig.getList` / `getSet`: a YAML list, or a string split at `,` and `;`
/// (each part trimmed, empty parts dropped); the default when absent.
pub(crate) fn compose_list(cfg: &RuleConfig, key: &str) -> Vec<String> {
    if !cfg.has(key) {
        return Vec::new();
    }
    let marker = "\u{0}";
    let s = cfg.str(key, marker);
    if s != marker {
        return s.split([',', ';']).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    }
    cfg.list(key, &[])
}

/// Whether a node kind is a `KtFunction`: named and anonymous functions, constructors and the
/// function literal of a lambda.
pub(crate) fn is_function_kind(k: K) -> bool {
    matches!(k, K::Fun | K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral)
}

/// `KtAnnotated.annotationEntries`: the entries of the declaration's modifier list, those inside
/// `@[…]` groups included.
pub(crate) fn annotation_entries<'a>(f: &'a KtFile, decl: u32) -> impl Iterator<Item = u32> + 'a {
    let list = f.tree.child(decl, K::ModifierList);
    list.into_iter().flat_map(move |l| f.tree.children(l)).flat_map(move |c| {
        let (a, b) = match f.tree.k(c) {
            K::AnnotationEntry => (Some(c), None),
            K::Annotation => (None, Some(f.tree.children(c).filter(move |&e| f.tree.k(e) == K::AnnotationEntry))),
            _ => (None, None),
        };
        a.into_iter().chain(b.into_iter().flatten())
    })
}

/// `KtAnnotationEntry.calleeExpression?.text`: the annotation's type as written, type arguments
/// included (lintel keeps those beside the `TypeReference`; PSI has them inside the callee).
pub(crate) fn annotation_callee_text<'a>(f: &KtFile<'a>, entry: u32) -> &'a [u8] {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return b"" };
    let start = f.span(ty).0;
    let mut end = f.span(ty).1;
    if let Some(args) = f.tree.child(entry, K::TypeArgumentList) {
        if args > ty {
            end = f.span(args).1;
        }
    }
    &f.src[start as usize..end as usize]
}

/// compose-rules' `KtAnnotated.isComposable`: an annotation whose callee is written `Composable`.
pub(crate) fn is_composable(f: &KtFile, decl: u32) -> bool {
    annotation_entries(f, decl).any(|e| annotation_callee_text(f, e) == b"Composable")
}

/// `KtAnnotated.isAnnotatedWith(names)`: an annotation whose callee text is one of the names.
pub(crate) fn is_annotated_with(f: &KtFile, decl: u32, names: &[String]) -> bool {
    !names.is_empty() && annotation_entries(f, decl).any(|e| names.iter().any(|n| n.as_bytes() == annotation_callee_text(f, e)))
}

/// `KtAnnotated.isPreview`: an annotation whose callee text contains `Preview`.
pub(crate) fn is_preview(f: &KtFile, decl: u32) -> bool {
    annotation_entries(f, decl).any(|e| contains(annotation_callee_text(f, e), b"Preview"))
}

pub(crate) fn contains(hay: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|w| w == needle)
}

/// `KtParameter.typeReference?.text`.
pub(crate) fn param_type_text<'a>(f: &KtFile<'a>, param: u32) -> Option<&'a [u8]> {
    f.tree.children(param).find(|&c| f.tree.k(c) == K::TypeReference).map(|t| f.text(t))
}

/// `KtParameter.name` (unquoted), or the names of a destructured parameter's entries.
pub(crate) fn param_names<'a>(f: &'a KtFile, param: u32) -> impl Iterator<Item = &'a [u8]> + 'a {
    let own = f.name(param);
    let entries = if own.is_none() { f.tree.child(param, K::DestructuringDeclaration) } else { None };
    own.into_iter().chain(entries.into_iter().flat_map(move |d| f.tree.children(d).filter_map(move |e| f.name(e))))
}

/// `modifierTypeNames(config)`: `Modifier`, `GlanceModifier` and the `customModifiers` option.
pub(crate) fn modifier_type_names(cfg: &RuleConfig) -> Vec<String> {
    let mut v = vec!["Modifier".to_string(), "GlanceModifier".to_string()];
    v.extend(compose_list(cfg, "customModifiers"));
    v
}

pub(crate) fn in_names(names: &[String], s: &[u8]) -> bool {
    names.iter().any(|n| n.as_bytes() == s)
}

/// `KtCallableDeclaration.isModifier(config)`: its type is written as one of the modifier types.
pub(crate) fn is_modifier_param(f: &KtFile, param: u32, types: &[String]) -> bool {
    param_type_text(f, param).map_or(false, |t| in_names(types, t))
}

/// `KtFunction.modifierParameter(config)`: the one named `modifier`, else the first.
pub(crate) fn modifier_parameter(f: &KtFile, fun: u32, types: &[String]) -> Option<u32> {
    let mut first = None;
    for p in value_params(f, fun) {
        if is_modifier_param(f, p, types) {
            if f.name(p) == Some(b"modifier") {
                return Some(p);
            }
            first = first.or(Some(p));
        }
    }
    first
}

/// `KtCallableDeclaration.isModifierReceiver(config)`: its receiver type is a modifier type.
pub(crate) fn is_modifier_receiver(f: &KtFile, fun: u32, types: &[String]) -> bool {
    if f.tree.k(fun) != K::Fun {
        return false;
    }
    let Some(r) = receiver_type(f, fun) else { return false };
    // Shared parser issue: a nullable receiver (`Modifier?.x()`) loses its `?`, which the lexer
    // joined into the `?.` after it; PSI's receiver text is `Modifier?`.
    let end = f.tree.tok_end[r as usize];
    if f.tok(end).kind == T::SafeAccess {
        let t = f.text(r);
        return types.iter().any(|n| n.len() == t.len() + 1 && n.as_bytes().starts_with(t) && n.ends_with('?'));
    }
    in_names(types, f.text(r))
}

/// `KtCallExpression.calleeExpression?.text`.
pub(crate) fn callee_text<'a>(f: &KtFile<'a>, call: u32) -> &'a [u8] {
    match f.tree.first_child(call) {
        Some(c) if !matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument | K::TypeArgumentList) => f.text(c),
        _ => b"",
    }
}

/// Whether the first character of the callee text is upper case (`Char.isUpperCase`).
pub(crate) fn callee_starts_upper(f: &KtFile, call: u32) -> bool {
    let t = callee_text(f, call);
    std::str::from_utf8(t).ok().and_then(|s| s.chars().next()).map_or(false, java::is_upper_case)
}

/// `KtCallExpression.valueArguments`: the arguments in parentheses, then the trailing lambdas.
pub(crate) fn call_args<'a>(f: &'a KtFile, call: u32) -> impl Iterator<Item = u32> + 'a {
    value_args(f, call).chain(f.tree.children(call).filter(move |&c| f.tree.k(c) == K::LambdaArgument))
}

/// `KtValueArgument.getArgumentExpression()` (for a lambda argument: the lambda, as written).
pub(crate) fn arg_expr(f: &KtFile, arg: u32) -> Option<u32> {
    if f.tree.k(arg) == K::LambdaArgument {
        f.tree.first_child(arg)
    } else {
        arg_expression(f, arg)
    }
}

/// `getArgumentName()?.text`.
pub(crate) fn arg_name<'a>(f: &KtFile<'a>, arg: u32) -> Option<&'a [u8]> {
    f.tree.child(arg, K::ValueArgumentName).map(|n| f.text(n))
}

/// Whether a node is a `KtReferenceExpression` (a simple name, a call, an array access, a
/// collection literal or an operation reference).
pub(crate) fn is_reference(k: K) -> bool {
    matches!(k, K::NameRef | K::Call | K::ArrayAccess | K::CollectionLiteral | K::OperationRef)
}

/// `KtDotQualifiedExpression.rootExpression`: the receiver at the start of a `.` chain.
pub(crate) fn root_expression(f: &KtFile, dot: u32) -> u32 {
    let mut cur = f.tree.first_child(dot).unwrap_or(dot);
    while f.tree.k(cur) == K::DotQualified {
        match f.tree.first_child(cur) {
            Some(r) => cur = r,
            None => break,
        }
    }
    cur
}

/// The selector of a `.`/`?.` expression.
pub(crate) fn selector(f: &KtFile, q: u32) -> Option<u32> {
    qualified_parts(f, q).map(|(_, s)| s)
}

/// compose-rules' `KtDotQualifiedExpression.hasModifierAsChainArgument`: a `then(…)` in the chain
/// whose argument is one of the names, or a chain rooted at one.
fn has_modifier_as_chain_argument(f: &KtFile, dot: u32, names: &[&[u8]]) -> bool {
    let mut cur = Some(dot);
    while let Some(d) = cur {
        if let Some(sel) = selector(f, d).filter(|&s| f.tree.k(s) == K::Call) {
            if callee_text(f, sel) == b"then" {
                for arg in call_args(f, sel) {
                    let Some(e) = arg_expr(f, arg) else { continue };
                    let e = deparenthesize(f, e);
                    match f.tree.k(e) {
                        k if is_reference(k) => {
                            if names.contains(&f.text(e)) {
                                return true;
                            }
                        }
                        K::DotQualified => {
                            if names.contains(&f.text(root_expression(f, e))) {
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        cur = f.tree.first_child(d).filter(|&r| f.tree.k(r) == K::DotQualified);
    }
    false
}

/// `KtCallExpression.argumentsUsingModifiers(names, modifierTypeNames)`.
pub(crate) fn arguments_using_modifiers(f: &KtFile, call: u32, names: &[&[u8]], types: &[String]) -> Vec<u32> {
    call_args(f, call).filter(|&a| argument_uses_modifiers(f, a, names, types)).collect()
}

pub(crate) fn argument_uses_modifiers(f: &KtFile, arg: u32, names: &[&[u8]], types: &[String]) -> bool {
    let Some(e) = arg_expr(f, arg) else { return false };
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        k if is_reference(k) => names.contains(&f.text(e)),
        K::DotQualified => {
            let root = f.text(root_expression(f, e));
            names.contains(&root) || (in_names(types, root) && has_modifier_as_chain_argument(f, e, names))
        }
        _ => false,
    }
}

/// `KtCallExpression.isUsingModifiers(names, modifierTypeNames)`.
pub(crate) fn is_using_modifiers(f: &KtFile, call: u32, names: &[&[u8]], types: &[String]) -> bool {
    call_args(f, call).any(|a| argument_uses_modifiers(f, a, names, types))
}

/// `KtCallExpression.parametersBeingUsedFrom(names, modifierTypeNames)`.
pub(crate) fn parameters_being_used_from<'a>(f: &KtFile<'a>, call: u32, names: &[&[u8]], types: &[String]) -> Vec<&'a [u8]> {
    let mut out: Vec<&'a [u8]> = Vec::new();
    let mut add = |s: &'a [u8]| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    for arg in call_args(f, call) {
        let Some(e) = arg_expr(f, arg) else { continue };
        let e = deparenthesize(f, e);
        match f.tree.k(e) {
            k if is_reference(k) => {
                if names.contains(&f.text(e)) {
                    add(f.text(e));
                }
            }
            K::DotQualified => {
                let root = f.text(root_expression(f, e));
                if names.contains(&root) {
                    add(root);
                }
                if names.contains(&root) || in_names(types, root) {
                    let mut cur = Some(e);
                    while let Some(d) = cur {
                        if let Some(sel) = selector(f, d).filter(|&s| f.tree.k(s) == K::Call) {
                            if callee_text(f, sel) == b"then" {
                                for a2 in call_args(f, sel) {
                                    let Some(x) = arg_expr(f, a2) else { continue };
                                    let x = deparenthesize(f, x);
                                    match f.tree.k(x) {
                                        k if is_reference(k) => {
                                            if names.contains(&f.text(x)) {
                                                add(f.text(x));
                                            }
                                        }
                                        K::DotQualified => {
                                            let r = f.text(root_expression(f, x));
                                            if names.contains(&r) {
                                                add(r);
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                        cur = f.tree.first_child(d).filter(|&r| f.tree.k(r) == K::DotQualified);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// `KtCallExpression.isFullyShadowed(names, origin, modifierTypeNames)`: every name the call uses
/// is a parameter of a function or lambda between the call and `origin`.
pub(crate) fn is_fully_shadowed(f: &KtFile, call: u32, names: &[&[u8]], origin: u32, types: &[String]) -> bool {
    let current = parameters_being_used_from(f, call, names, types);
    if current.is_empty() {
        return false;
    }
    current.iter().all(|name| {
        let mut p = f.tree.parent_of(call);
        while let Some(a) = p {
            if a == origin {
                break;
            }
            if is_function_kind(f.tree.k(a)) && value_params(f, a).any(|vp| param_names(f, vp).any(|n| n == *name)) {
                return true;
            }
            p = f.tree.parent_of(a);
        }
        false
    })
}

/// The `KtReferenceExpression`s inside a node whose parent is neither a call (a callee) nor a
/// `ValueArgumentName`, with their text: the nodes, plus the name of each `$name` template entry
/// (PSI has a name reference inside the entry; lintel's entry is a leaf).
fn references_in<'a>(f: &'a KtFile, n: u32) -> impl Iterator<Item = &'a [u8]> + 'a {
    f.tree.descendants(n).filter_map(move |c| match f.tree.k(c) {
        k if is_reference(k) => {
            let parent = f.tree.parent_of(c).map(|p| f.tree.k(p));
            if parent == Some(K::Call) || parent == Some(K::ValueArgumentName) {
                None
            } else {
                Some(f.text(c))
            }
        }
        K::ShortTemplateEntry => {
            let t = f.text(c);
            let name = &t[1.min(t.len())..];
            // `$this` holds a KtThisExpression, not a reference.
            if name == b"this" {
                None
            } else {
                Some(name)
            }
        }
        _ => None,
    })
}

/// `KtBlockExpression.findModifierManipulations(contains)`: the names of the local properties
/// (direct statements of the block) that mention one of the names.
fn find_modifier_manipulations<'a>(f: &KtFile<'a>, block: u32, pred: impl Fn(&[u8]) -> bool, out: &mut Vec<&'a [u8]>) {
    let mut found: Vec<&'a [u8]> = Vec::new();
    for st in f.tree.children(block) {
        if f.tree.k(st) != K::Property {
            continue;
        }
        if references_in(f, st).any(|t| pred(t)) {
            if let Some(nn) = f.name_node(st) {
                found.push(f.text(nn));
            }
        }
    }
    for n in found {
        if !out.contains(&n) {
            out.push(n);
        }
    }
}

/// `KtBlockExpression.obtainAllModifierNames(initialName)`: the name and every local property
/// derived from it, followed until nothing new appears. A nested block (a lambda, a branch, a
/// local function) only follows the names its enclosing functions' parameters do not shadow.
pub(crate) fn obtain_all_modifier_names<'a>(f: &KtFile<'a>, root: u32, initial: &'a [u8]) -> Vec<&'a [u8]> {
    let mut names: Vec<&'a [u8]> = vec![initial];
    loop {
        let last = names.len();
        let snapshot = names.clone();
        find_modifier_manipulations(f, root, |t| snapshot.contains(&t), &mut names);
        // The root block itself is visited again by the original with a subset of the names,
        // which adds nothing; only the nested blocks matter.
        for b in f.tree.descendants(root) {
            if f.tree.k(b) != K::Block {
                continue;
            }
            let mut accessible: Vec<&'a [u8]> = names.clone();
            let mut p = f.tree.parent_of(b);
            while let Some(a) = p {
                if a == root {
                    break;
                }
                if is_function_kind(f.tree.k(a)) {
                    for vp in value_params(f, a) {
                        for pn in param_names(f, vp) {
                            accessible.retain(|x| *x != pn);
                        }
                    }
                }
                p = f.tree.parent_of(a);
            }
            if accessible.is_empty() {
                continue;
            }
            find_modifier_manipulations(f, b, |t| accessible.contains(&t), &mut names);
        }
        if names.len() == last {
            return names;
        }
    }
}

/// `ComposableNonEmittersList`: composables that emit into their own window.
pub(crate) const NON_EMITTERS: &[&[u8]] =
    &[b"AlertDialog", b"DatePickerDialog", b"Dialog", b"DropdownMenu", b"ModalBottomSheetLayout", b"ModalBottomSheet", b"Popup"];

/// `ComposableEmittersList`: composables known to emit content.
pub(crate) const EMITTERS: &[&[u8]] = &[
    b"BasicTextField", b"Box", b"Canvas", b"ClickableText", b"Column", b"Icon", b"Image", b"Layout", b"LazyColumn", b"LazyRow",
    b"LazyVerticalGrid", b"Row", b"Spacer", b"Text", b"BottomDrawer", b"Button", b"Card", b"Checkbox",
    b"CircularProgressIndicator", b"Divider", b"DropdownMenu", b"DropdownMenuItem", b"ExposedDropdownMenuBox",
    b"ExtendedFloatingActionButton", b"FloatingActionButton", b"IconButton", b"IconToggleButton", b"LeadingIconTab",
    b"LinearProgressIndicator", b"ListItem", b"ModalBottomSheetLayout", b"ModalDrawer", b"NavigationRail",
    b"NavigationRailItem", b"OutlinedButton", b"OutlinedTextField", b"RadioButton", b"Scaffold", b"ScrollableTabRow",
    b"Slider", b"SnackbarHost", b"Surface", b"SwipeToDismiss", b"Switch", b"Tab", b"TabRow", b"TextButton", b"TopAppBar",
    b"AssistChip", b"DatePickerDialog", b"DockedSearchBar", b"ElevatedAssistChip", b"ElevatedFilterChip",
    b"ElevatedSuggestionChip", b"ExposedDropdownMenuBox", b"FilterChip", b"HorizontalDivider", b"InputChip", b"InputField",
    b"ModalBottomSheet", b"NavigationBar", b"NavigationBarItem", b"PlainTooltip", b"RichTooltip", b"SearchBar",
    b"SuggestionChip", b"VerticalDivider", b"BottomNavigation", b"BottomNavigationContent", b"BottomNavigationSurface",
    b"FlowColumn", b"FlowRow", b"HorizontalPager", b"HorizontalPagerIndicator", b"SwipeRefresh", b"SwipeRefreshIndicator",
    b"TopAppBarContent", b"TopAppBarSurface", b"VerticalPager", b"VerticalPagerIndicator", b"WebView",
];

/// The emitter options of a rule: `contentEmitters` and `contentEmittersDenylist`.
#[derive(Default)]
pub(crate) struct Emitters {
    pub extra: Vec<String>,
    pub deny: Vec<String>,
}

impl Emitters {
    pub(crate) fn from_cfg(cfg: &RuleConfig) -> Emitters {
        Emitters { extra: compose_list(cfg, "contentEmitters"), deny: compose_list(cfg, "contentEmittersDenylist") }
    }

    /// `KtCallExpression.isInContentEmittersDenylist(config)`.
    pub(crate) fn in_denylist(&self, f: &KtFile, call: u32) -> bool {
        let name = callee_text(f, call);
        NON_EMITTERS.contains(&name) || in_names(&self.deny, name)
    }

    /// `KtCallExpression.emitsContent(config)`.
    pub(crate) fn call_emits(&self, f: &KtFile, call: u32) -> bool {
        let name = callee_text(f, call);
        if self.in_denylist(f, call) {
            return false;
        }
        if EMITTERS.contains(&name) || in_names(&self.extra, name) {
            return true;
        }
        // containsComposablesWithModifiers: a `modifier =` argument, or a `Modifier.…` chain.
        call_args(f, call).any(|a| arg_name(f, a) == Some(b"modifier"))
            || call_args(f, call).any(|a| {
                arg_expr(f, a).map_or(false, |e| f.tree.k(e) == K::DotQualified && f.text(root_expression(f, e)) == b"Modifier")
            })
    }

    /// `KtFunction.emitsContent(config)`: a composable with a call inside that emits, not looking
    /// inside the calls on the denylist.
    pub(crate) fn function_emits(&self, f: &KtFile, fun: u32) -> bool {
        if !is_composable(f, fun) {
            return false;
        }
        let end = f.tree.end[fun as usize];
        let mut n = fun + 1;
        while n < end {
            if f.tree.k(n) == K::Call {
                if self.in_denylist(f, n) {
                    n = f.tree.end[n as usize];
                    continue;
                }
                if self.call_emits(f, n) {
                    return true;
                }
            }
            n += 1;
        }
        false
    }
}

/// `KtFunction.definedInInterface`: a member of an interface's body.
pub(crate) fn defined_in_interface(f: &KtFile, fun: u32) -> bool {
    let Some(body) = f.tree.parent_of(fun).filter(|&p| f.tree.k(p) == K::ClassBody) else { return false };
    f.tree.parent_of(body).map_or(false, |c| f.tree.k(c) == K::Class && is_interface(f, c))
}

/// `KtNamedFunction.isNested`: inside another named function.
pub(crate) fn is_nested(f: &KtFile, fun: u32) -> bool {
    f.tree.ancestor(fun, &[K::Fun]).is_some()
}

/// `KtNamedFunction.hasAnyContextArguments`: context receivers or parameters, or a text that
/// starts with `context(`.
pub(crate) fn has_any_context_arguments(f: &KtFile, fun: u32) -> bool {
    let Some(list) = f.tree.child(fun, K::ModifierList) else { return false };
    let Some(ctx) = f.tree.child(list, K::ContextReceiverList) else { return false };
    f.tree.first_child(ctx).is_some() || (psi_start(f, fun) == f.span(fun).0 && f.span(ctx).0 == f.span(fun).0)
}

/// The visibility keyword that comes first in a modifier list (`visibilityModifierType()`).
pub(crate) fn visibility(f: &KtFile, decl: u32) -> Option<Soft> {
    let list = f.tree.child(decl, K::ModifierList)?;
    let mut kids = f.tree.children(list);
    let mut next_kid = kids.next();
    let mut t = f.tree.tok_start[list as usize];
    let end = f.tree.tok_end[list as usize];
    while t < end {
        if let Some(kid) = next_kid {
            if t >= f.tree.tok_start[kid as usize] {
                t = f.tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        let s = f.tok(t).soft();
        if matches!(s, Soft::Private | Soft::Public | Soft::Protected | Soft::Internal) {
            return Some(s);
        }
        t += 1;
    }
    None
}

/// `KtPsiUtil.isLocal(declaration)` for a function, constructor or property:
/// `getEnclosingElementForLocalDeclaration` finds an enclosing block, parameter, value argument,
/// initializer, or a top-level / member declaration around it.
pub(crate) fn is_local_declaration(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let parent_kind = |n: u32| tree.parent_of(n).map(|p| tree.k(p));
    // `isNonLocalCallable`: a property or function that is not itself local.
    let non_local_callable = match tree.k(decl) {
        K::Property | K::Fun => matches!(parent_kind(decl), Some(K::File) | Some(K::ClassBody)),
        K::PrimaryConstructor | K::SecondaryConstructor => true,
        _ => false,
    };
    let member_of_object_expression = |n: u32| {
        let Some(body) = tree.parent_of(n).filter(|&b| tree.k(b) == K::ClassBody) else { return false };
        let Some(obj) = tree.parent_of(body).filter(|&o| tree.k(o) == K::ObjectDeclaration) else { return false };
        parent_kind(obj) == Some(K::ObjectLiteral)
    };
    let mut cur = tree.parent_of(decl);
    while let Some(c) = cur {
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        match tree.k(c) {
            K::File => return false,
            K::ClassInitializer => return true,
            K::Property | K::Fun | K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral => {
                if pk == Some(K::File) || (pk == Some(K::ClassBody) && !member_of_object_expression(c)) {
                    return true;
                }
            }
            K::ValueParameter => return true,
            K::ValueArgument | K::LambdaArgument if !non_local_callable => return true,
            K::Block if !non_local_callable || pk != Some(K::FunctionLiteral) => return true,
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                if let Some(grand) = parent.and_then(|p| tree.parent_of(p)) {
                    if matches!(tree.k(grand), K::Class | K::ObjectDeclaration) && parent_kind(grand) != Some(K::ObjectLiteral) {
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

/// psiUtil's `KtModifierListOwner.isPublic`: not local, and no visibility keyword or `public`.
pub(crate) fn is_public(f: &KtFile, decl: u32) -> bool {
    !is_local_declaration(f, decl) && matches!(visibility(f, decl), None | Some(Soft::Public))
}
