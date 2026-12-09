//! lint's `WrongGradleMethodDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongGradleMethodDetector.kt`.
//! Issues:
//! - WrongGradleMethod: Wrong Gradle method invoked (gradle)
//!
//! Outside the IDE (`./gradlew lint`, the command line) lint has no Gradle classpath for build
//! scripts and runs `checkCli`: two hard-coded patterns, both decided by names, so both are
//! ported exactly. Only a call with a trailing lambda is looked at (`KtCallElement` whose last
//! value argument is a `KtLambdaArgument`):
//! - `firebaseAppDistribution { … }` anywhere, in a file whose text does not contain
//!   `com.google.firebase.appdistribution.gradle.`: the call resolves to a generated accessor
//!   rather than the plugin's extension function;
//! - `dependencies { … }` whose grandparent block (as `UastGradleVisitor` names it) is
//!   `buildTypes` or `productFlavors`.
//!
//! The IDE path (`checkIde`, resolving receiver types) is not what lint runs from Gradle or the
//! command line. greenlight reads `*.gradle.kts` only (Groovy build scripts are not parsed).
//!
//! The `dsl` module below emulates `UastGradleVisitor`, lint's visitor of Kotlin build scripts,
//! for the Gradle checks of this batch (`checkMethodCall` and `checkDslPropertyAssignment` with
//! their parent names, values and cookies).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WRONG_GRADLE_METHOD: RuleMeta = RuleMeta {
    id: "WrongGradleMethod",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_GRADLE_METHOD];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A finding in a build script, decided once the module is known (`n` = 0 firebase, 1 build
/// type, 2 product flavor; `a` the name of the container for the message, if any).
const CANDIDATE: u16 = 1;

const FIREBASE_APP_DISTRIBUTION_MESSAGE: &str = "This does not resolve to the right method; you need to explicitly add `import com.google.firebase.appdistribution.gradle.firebaseAppDistribution` to this file!";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !dsl::is_lint_build_script(f.path) {
            return;
        }
        let Some(name) = dsl::method_name(f, n) else { return };
        if name != b"firebaseAppDistribution" && name != b"dependencies" {
            return;
        }
        // `call.valueArguments.lastOrNull() is KtLambdaArgument`: lambda arguments come last.
        if f.tree.child(n, K::LambdaArgument).is_none() {
            return;
        }
        // `context.getLocation(ktCall.getCallNameExpression())`.
        let at = f.span(f.tree.first_child(n).unwrap_or(n)).0;
        if name == b"firebaseAppDistribution" {
            // `context.getContents()?.contains(FIREBASE_APP_DISTRIBUTION_PKG_PREFIX) == false`
            if contains(f.src, b"com.google.firebase.appdistribution.gradle.") {
                return;
            }
            out.fact(CANDIDATE, n, at, b"", b"", b"", 0);
            return;
        }
        let parents = dsl::call_parents(f, n);
        let kind = match parents.parent_parent {
            Some(b"buildTypes") => 1,
            Some(b"productFlavors") => 2,
            _ => return,
        };
        // `ktsCall?.parentLambda()?.getContainerName() ?: parent`
        let container = match container_name(f, n) {
            Container::Name(c) => Some(c),
            Container::None => parents.parent.map(|p| p.to_vec()),
            Container::Unknown => return,
        };
        match container {
            Some(c) => out.fact(CANDIDATE, n, at, &c, b"", b"", kind | 4),
            None => out.fact(CANDIDATE, n, at, b"", b"", b"", kind),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(CANDIDATE) {
            if !dsl::scanned_by_lint(p, fact.file) {
                continue;
            }
            let msg = match fact.n & 3 {
                0 => FIREBASE_APP_DISTRIBUTION_MESSAGE.to_string(),
                kind => {
                    let in_build_type = kind == 1;
                    let parent = (fact.n & 4 != 0).then(|| p.str(fact.a));
                    error_message(parent, in_build_type)
                }
            };
            out.report(&WRONG_GRADLE_METHOD, fact, msg);
        }
    }
}

/// `getErrorMessage("Project", "org.gradle.api.Project", dependenciesParent, null, inBuildType,
/// inProductFlavor)`, with one of the last two true.
fn error_message(dependencies_parent: Option<&str>, in_build_type: bool) -> String {
    let what = if in_build_type { "build types" } else { "product flavors" };
    let mut s = format!(
        "Suspicious receiver type; this does not apply to {what}. This will apply to a receiver of type `Project`, found in one of the enclosing lambdas. Make sure it's declared in the right place in the file."
    );
    if let Some(parent) = dependencies_parent {
        let container = if in_build_type { "build type" } else { "product flavor" };
        s.push_str(&format!(" If you wanted a {container} specific dependency, use `{parent}Implementation` rather than `implementation` in the top level `dependencies` block."));
    }
    s
}

enum Container {
    Name(Vec<u8>),
    /// `getContainerName()` is null: no enclosing call, or a container argument that is not a
    /// constant.
    None,
    /// An argument whose constant value greenlight cannot work out (a name it cannot resolve to a
    /// local `val`, a call, a qualified name): the finding is left out.
    Unknown,
}

/// `ktsCall.parentLambda()?.getContainerName()`: the call around the nearest lambda enclosing
/// the call, by its callee's text; for `getByName`, `create`, `maybeCreate`, `named` and
/// `register`, the string constant of its first argument instead.
fn container_name(f: &KtFile, call: u32) -> Container {
    let t = f.tree;
    let Some(lambda) = t.ancestor(call, &[K::Lambda]) else { return Container::None };
    let Some(outer) = t.ancestor(lambda, &[K::Call]) else { return Container::None };
    let Some(callee) = t.first_child(outer) else { return Container::None };
    let name = f.text(callee);
    match name {
        b"getByName" | b"create" | b"maybeCreate" | b"named" | b"register" => {
            // `ConstantEvaluator.evaluateString(null, firstArgument, false)`.
            let Some(e) = value_args(f, outer).next().and_then(|arg| arg_expression(f, arg)) else { return Container::None };
            match const_string(f, e, 0) {
                Some(v) => Container::Name(v),
                None => Container::Unknown,
            }
        }
        _ => Container::Name(name.to_vec()),
    }
}

/// The string `ConstantEvaluator` computes for an expression, where greenlight can follow it: a
/// string literal, `+` of such, and a name that refers to a local (or script-level) `val`
/// declared before it in an enclosing block with such an initializer (lint resolves the name
/// and evaluates the initializer). None for anything else.
fn const_string(f: &KtFile, e: u32, depth: u32) -> Option<Vec<u8>> {
    let t = f.tree;
    if depth > 8 {
        return None;
    }
    let e = deparenthesize(f, e);
    match t.k(e) {
        K::StringTemplate => plain_string(f, e).map(|s| s.to_vec()),
        K::Binary if f.op_kind(e) == T::Plus => {
            let mut a = const_string(f, t.first_child(e)?, depth + 1)?;
            a.extend(const_string(f, t.last_child(e)?, depth + 1)?);
            Some(a)
        }
        K::NameRef => {
            let name = f.text(e);
            let start = f.span(e).0;
            let mut scope = t.parent_of(e);
            while let Some(s) = scope {
                if t.k(s) == K::Block {
                    // The nearest declaration before the use wins.
                    let found = t.children(s).filter(|&d| f.span(d).0 < start).filter(|&d| t.k(d) == K::Property && f.name(d) == Some(name)).last();
                    if let Some(d) = found {
                        if f.own_token(d, T::Val).is_none() {
                            return None;
                        }
                        let init = initializer(f, d)?;
                        return const_string(f, init, depth + 1);
                    }
                }
                scope = t.parent_of(s);
            }
            None
        }
        _ => None,
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// lint's visitor of Kotlin build scripts (`UastGradleVisitor`), on greenlight's tree.
///
/// lint walks the script's UAST and, for each call, calls `checkMethodCall(statement, parent,
/// parentParent, namedArguments, unnamedArguments, cookie)`, and for each assignment (`=`, `+=`,
/// … : UAST's `AssignOperator`s) and each one-argument call written as a statement of a block
/// lambda, `checkDslPropertyAssignment(property, value, parent, parentParent, …)`. The names it
/// passes are source texts: a call's name, the receivers written before it, and the calls whose
/// lambdas enclose it (`getSurroundingNamedBlock`: up through calls and binary expressions it is
/// an operand or argument of, then a statement of a lambda's block, that lambda's call).
pub(crate) mod dsl {
    use crate::rules::prelude::*;

    /// Whether lint reads this file as a module's build script (`Project.getGradleBuildScripts`:
    /// `build.gradle.kts` and `settings.gradle.kts` in the module's directory). Whether the
    /// directory is a lint project is decided in `finish` (`scanned_by_lint`).
    pub(crate) fn is_lint_build_script(path: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        name == "build.gradle.kts" || name == "settings.gradle.kts"
    }

    /// Whether lint analyses the build scripts of the module this file is in: the file sits in
    /// the module's own directory, and the module is a lint project. A module with an Android
    /// plugin is; the root project (`""`) usually is not (lint runs per module, and the root
    /// holds no Android plugin), so the root counts only when its kind is known; any other
    /// module counts unless known otherwise.
    pub(crate) fn scanned_by_lint(p: &Project, file: u32) -> bool {
        let m = p.module(file);
        if m == u32::MAX {
            return false;
        }
        let dir = p.modules[m as usize].as_str();
        let path = p.path(file);
        let file_dir = path.rfind('/').map(|i| &path[..i]).unwrap_or("");
        if file_dir != dir {
            return false;
        }
        !dir.is_empty() || p.module_info[m as usize].kind != ModuleKind::Unknown
    }

    /// `project.isLibrary` is false: the module applies the application plugin. A module whose
    /// kind greenlight does not know (a convention plugin) is left out.
    pub(crate) fn is_application(p: &Project, file: u32) -> bool {
        scanned_by_lint(p, file) && p.module_info(file).map(|m| m.kind) == Some(ModuleKind::Application)
    }

    /// Where an expression sits, as UAST sees its parent.
    enum UParent {
        /// An argument (or lambda argument) of this call.
        Call(u32),
        /// An operand of this binary expression.
        Binary(u32),
        /// A statement of the block of this lambda.
        LambdaStatement(u32),
        Other,
    }

    fn uast_parent(f: &KtFile, n: u32) -> UParent {
        let t = f.tree;
        let Some(p) = t.parent_of(n) else { return UParent::Other };
        match t.k(p) {
            K::ValueArgument => match t.parent_of(p).and_then(|l| t.parent_of(l)) {
                Some(c) if t.k(c) == K::Call => UParent::Call(c),
                _ => UParent::Other,
            },
            K::LambdaArgument => match t.parent_of(p) {
                Some(c) if t.k(c) == K::Call => UParent::Call(c),
                _ => UParent::Other,
            },
            // `?:` is UAST's elvis expression, not a binary one.
            K::Binary if f.op_kind(p) != T::Elvis => UParent::Binary(p),
            K::Block => match t.parent_of(p) {
                Some(fl) if t.k(fl) == K::FunctionLiteral => match t.parent_of(fl) {
                    Some(l) if t.k(l) == K::Lambda => UParent::LambdaStatement(l),
                    _ => UParent::Other,
                },
                _ => UParent::Other,
            },
            _ => UParent::Other,
        }
    }

    /// The call a lambda is an argument of (its UAST parent), if any.
    fn lambda_call(f: &KtFile, lambda: u32) -> Option<u32> {
        match uast_parent(f, lambda) {
            UParent::Call(c) => Some(c),
            _ => None,
        }
    }

    /// `getSurroundingNamedBlock(node)`.
    fn surrounding_named_block(f: &KtFile, n: u32) -> Option<u32> {
        let mut cur = n;
        loop {
            match uast_parent(f, cur) {
                UParent::Call(c) => cur = c,
                UParent::Binary(b) => cur = b,
                UParent::LambdaStatement(l) => return lambda_call(f, l),
                UParent::Other => return None,
            }
        }
    }

    /// `isMethodCallInClosure(node)`.
    pub(crate) fn is_method_call_in_closure(f: &KtFile, n: u32) -> bool {
        let Some(block) = surrounding_named_block(f, n) else { return false };
        match uast_parent(f, n) {
            UParent::Binary(b) => is_method_call_in_closure(f, b),
            UParent::LambdaStatement(l) => lambda_call(f, l) == Some(block),
            _ => false,
        }
    }

    /// `getMethodName(call)`: the callee's identifier as written (backticks included). None for
    /// a callee that is not a name (`"release" { }`, `(f)()`).
    pub(crate) fn method_name<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
        let c = f.tree.first_child(call)?;
        (f.tree.k(c) == K::NameRef).then(|| f.text(c))
    }

    /// `call.receiver`: what is written before `.` when the call is a qualified expression's
    /// selector.
    fn call_receiver(f: &KtFile, call: u32) -> Option<u32> {
        let t = f.tree;
        let p = t.parent_of(call)?;
        if !matches!(t.k(p), K::DotQualified | K::SafeQualified) || t.last_child(p) != Some(call) {
            return None;
        }
        t.first_child(p)
    }

    /// `getPropertyHierarchy(expression)`: the selectors' texts from the last, then the
    /// innermost receiver's.
    fn push_property_hierarchy<'a>(f: &KtFile<'a>, e: u32, out: &mut Vec<Option<&'a [u8]>>) {
        let t = f.tree;
        let mut r = e;
        while matches!(t.k(r), K::DotQualified | K::SafeQualified) {
            let (Some(recv), Some(sel)) = (t.first_child(r), t.last_child(r)) else { break };
            out.push(Some(f.text(sel)));
            r = recv;
        }
        out.push(Some(f.text(r)));
    }

    /// `getMethodCallHierarchy(call)`.
    fn push_method_call_hierarchy<'a>(f: &KtFile<'a>, call: u32, out: &mut Vec<Option<&'a [u8]>>) {
        if let Some(name) = method_name(f, call) {
            out.push(Some(name));
        }
        if let Some(r) = call_receiver(f, call) {
            push_property_hierarchy(f, r, out);
        }
    }

    /// `getParentsN(node, n)`.
    fn push_parents_n<'a>(f: &KtFile<'a>, node: u32, n: u32, out: &mut Vec<Option<&'a [u8]>>) {
        match surrounding_named_block(f, node) {
            None => out.push(None),
            Some(c) if n == 1 => push_method_call_hierarchy(f, c, out),
            Some(c) => push_parents_n(f, c, n - 1, out),
        }
    }

    pub(crate) struct Parents<'a> {
        pub parent: Option<&'a [u8]>,
        pub parent_parent: Option<&'a [u8]>,
    }

    /// The `parent` and `parentParent` `handleMethodCall` passes for a call.
    pub(crate) fn call_parents<'a>(f: &KtFile<'a>, call: u32) -> Parents<'a> {
        let mut v = Vec::new();
        push_method_call_hierarchy(f, call, &mut v);
        // `.drop(1)`
        let mut list: Vec<Option<&[u8]>> = v.split_off(1.min(v.len()));
        push_parents_n(f, call, 1, &mut list);
        push_parents_n(f, call, 2, &mut list);
        Parents { parent: list.first().copied().flatten(), parent_parent: list.get(1).copied().flatten() }
    }

    /// What `checkDslPropertyAssignment` receives: the property, its value's text, the parent
    /// names, and the cookies' nodes (the property, the value, the whole statement).
    #[allow(dead_code)]
    pub(crate) struct Assignment<'a> {
        pub property: &'a [u8],
        pub value: &'a [u8],
        pub parent: &'a [u8],
        pub parent_parent: Option<&'a [u8]>,
        pub property_node: u32,
        pub value_node: u32,
        pub statement: u32,
    }

    /// The property a statement assigns, cheaply, before anything else is computed: the last
    /// name of an assignment's target, or the name of a call.
    pub(crate) fn assigned_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
        let t = f.tree;
        match t.k(n) {
            K::Binary => {
                if !is_assignment(f, n) {
                    return None;
                }
                let mut l = t.first_child(n)?;
                if matches!(t.k(l), K::DotQualified | K::SafeQualified) {
                    l = t.last_child(l)?;
                }
                Some(f.text(l))
            }
            K::Call => method_name(f, n),
            _ => None,
        }
    }

    /// `node.isAssignment()`: the operator is one of UAST's `AssignOperator`s.
    fn is_assignment(f: &KtFile, n: u32) -> bool {
        matches!(f.op_kind(n), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
    }

    /// The `checkDslPropertyAssignment` call lint makes for an assignment (`K::Binary`) or a
    /// one-argument call in a block lambda (`K::Call`), if it makes one.
    pub(crate) fn assignment<'a>(f: &KtFile<'a>, n: u32) -> Option<Assignment<'a>> {
        let t = f.tree;
        match t.k(n) {
            K::Binary => {
                if !is_assignment(f, n) {
                    return None;
                }
                let left = t.first_child(n)?;
                let right = t.last_child(n)?;
                if right == left || t.k(right) == K::OperationRef {
                    return None;
                }
                let mut v = Vec::new();
                push_property_hierarchy(f, left, &mut v);
                push_parents_n(f, n, 1, &mut v);
                push_parents_n(f, n, 2, &mut v);
                Some(Assignment {
                    property: v[0]?,
                    value: f.text(right),
                    parent: v.get(1).copied().flatten().unwrap_or(b""),
                    parent_parent: v.get(2).copied().flatten(),
                    property_node: left,
                    value_node: right,
                    statement: n,
                })
            }
            K::Call => {
                let name = method_name(f, n)?;
                // One unnamed argument that is not a lambda: a value argument and no trailing
                // lambda.
                if t.child(n, K::LambdaArgument).is_some() {
                    return None;
                }
                let mut args = value_args(f, n);
                let arg = args.next()?;
                if args.next().is_some() || is_named_arg(f, arg) {
                    return None;
                }
                let e = arg_expression(f, arg)?;
                if t.k(e) == K::Lambda || !is_method_call_in_closure(f, n) {
                    return None;
                }
                let parents = call_parents(f, n);
                Some(Assignment {
                    property: name,
                    value: f.text(e),
                    parent: parents.parent.unwrap_or(b""),
                    parent_parent: parents.parent_parent,
                    // `node.methodIdentifier ?: node`
                    property_node: t.first_child(n)?,
                    value_node: e,
                    statement: n,
                })
            }
            _ => None,
        }
    }

    /// The texts of a call's arguments as `handleMethodCall` passes them: named ones by name,
    /// the others (trailing lambdas included) in order.
    pub(crate) fn arguments<'a>(f: &KtFile<'a>, call: u32) -> (Vec<(&'a [u8], &'a [u8])>, Vec<&'a [u8]>) {
        let t = f.tree;
        let (mut named, mut unnamed) = (Vec::new(), Vec::new());
        for arg in value_args(f, call) {
            let Some(e) = arg_expression(f, arg) else { continue };
            match t.child(arg, K::ValueArgumentName) {
                Some(name) => named.push((f.text(name), f.text(e))),
                None => unnamed.push(f.text(e)),
            }
        }
        for la in t.children(call).filter(|&c| t.k(c) == K::LambdaArgument) {
            unnamed.push(f.text(la));
        }
        (named, unnamed)
    }
}
