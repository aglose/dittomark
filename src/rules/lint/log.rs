//! lint's `LogDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LogDetector.kt`.
//! Issues:
//! - LogConditional: Unconditional Logging Calls (kotlin-syntactic, off by default)
//! - LongLogTag: Too Long Log Tags (kotlin-syntactic)
//! - LogTagMismatch: Mismatched Log Tags (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java). lint visits calls of `android.util.Log`'s `d`, `e`,
//! `i`, `v`, `w`, `println` and `isLoggable`. A call is one of those when it is written
//! `Log.d(…)` with `Log` naming `android.util.Log` (import, alias, `*`), fully qualified, or
//! `d(…)` with `android.util.Log.d` imported; and its argument count is one of the method's
//! overloads (the only way lint resolves it).
//!
//! What lint decides by resolving names (a tag's value, whether a message "performs work",
//! whether two tags are the same variable) greenlight decides for names declared in the same file,
//! found with Kotlin's scoping (locals before the use, parameters, members of the enclosing
//! classes and their companions, top-level properties not hidden by an explicit import), plus
//! `Obj.NAME` for an object or companion of a top-level class of the file and `this.NAME`. A
//! name declared elsewhere, or anything else that lint's answer depends on in ways the source
//! does not show, makes greenlight leave that one finding out rather than guess (see `Res`, `eval`,
//! `constness`, `tag_desc`).

use crate::rules::lint::bidirectional_text::uast_times;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static LOG_CONDITIONAL: RuleMeta = RuleMeta {
    id: "LogConditional",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LONG_LOG_TAG: RuleMeta = RuleMeta {
    id: "LongLogTag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOG_TAG_MISMATCH: RuleMeta = RuleMeta {
    id: "LogTagMismatch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LOG_CONDITIONAL, &LONG_LOG_TAG, &LOG_TAG_MISMATCH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

pub struct Check {
    min_sdk: u32,
}

impl Default for Check {
    fn default() -> Self {
        Check { min_sdk: 1 }
    }
}

const IS_LOGGABLE: &[u8] = b"isLoggable";
const PRINTLN: &[u8] = b"println";

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, call: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, call) else { return };
        let (counts, tag_index): (&[usize], usize) = match name {
            b"d" | b"e" | b"i" | b"v" | b"w" => (&[2, 3], 0),
            b"println" => (&[3], 1),
            b"isLoggable" => (&[2], 0),
            _ => return,
        };
        // The arguments, which must match one of the overloads for the call to resolve.
        if f.tree.child(call, K::LambdaArgument).is_some() {
            return;
        }
        let mut args = [0u32; 3];
        let mut count = 0;
        for a in value_args(f, call) {
            if count == 3 {
                return;
            }
            let Some(e) = arg_expression(f, a) else { return };
            args[count] = e;
            count += 1;
        }
        if !counts.contains(&count) || !is_log_call(f, call, name) {
            return;
        }
        let args = &args[..count];
        // UAST visits some calls twice (and some not at all); lint reports each visit.
        let times = uast_times(f, call);
        if times == 0 {
            return;
        }

        let within = name == IS_LOGGABLE || check_within_conditional(f, call, name, args, times, out);
        if matches!(name, b"i" | b"d" | b"v" | b"println") && !within {
            let message = if name == PRINTLN { 2 } else { 1 };
            // `performsWork`; undecidable: leave it out.
            if args.len() > message && performs_work(f, args[message]) == Some(true) {
                let at = match f.tree.parent_of(call) {
                    Some(p) if is_qualified(f, p) && f.tree.last_child(p) == Some(call) => f.span(p).0,
                    _ => f.span(call).0,
                };
                report_times(
                    out,
                    times,
                    &LOG_CONDITIONAL,
                    call,
                    at,
                    format!(
                        "The log call Log.{}(...) should be conditional: surround with `if (Log.isLoggable(...))` or `if (BuildConfig.DEBUG) {{ ... }}`",
                        String::from_utf8_lossy(name)
                    ),
                );
            }
        }

        // `context.project.minSdk <= 23` and the incident's `minSdkLessThan(23)`.
        if self.min_sdk < 23 {
            let arg = args[tag_index];
            if let Some(Val::Str(tag)) = eval(f, arg, 0) {
                let len = tag.encode_utf16().count();
                if len > 23 {
                    report_times(
                        out,
                        times,
                        &LONG_LOG_TAG,
                        call,
                        f.span(arg).0,
                        format!("The logging tag can be at most 23 characters, was {len} ({tag})"),
                    );
                }
            }
        }
    }
}

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

/// Whether the call resolves to a method of `android.util.Log`.
fn is_log_call(f: &KtFile, call: u32, name: &[u8]) -> bool {
    if let Some(p) = f.tree.parent_of(call) {
        if is_qualified(f, p) {
            if let Some((receiver, selector)) = qualified_parts(f, p) {
                if selector == call {
                    return match f.tree.k(receiver) {
                        K::NameRef => refers_to(f, f.text(receiver), "android.util.Log"),
                        K::DotQualified => f.text(receiver) == b"android.util.Log",
                        _ => false,
                    };
                }
            }
        }
    }
    // `d(…)` with `import android.util.Log.d`, unless a function of that name in the file
    // could be what it calls.
    let fq = format!("android.util.Log.{}", String::from_utf8_lossy(name));
    refers_to(f, name, &fq) && !f.tree.descendants(0).any(|n| f.tree.k(n) == K::Fun && f.name(n) == Some(name))
}

/// `checkWithinConditional`: walk up to the nearest `if` or `when` entry, stopping at a call, a
/// method, a class, a field or an initializer. A local named function and a lambda are not
/// methods in UAST (a local function is a variable holding a lambda), so the walk goes on
/// through them.
fn check_within_conditional(f: &KtFile, log_call: u32, name: &[u8], args: &[u32], times: u32, out: &mut Sink) -> bool {
    let mut cur = f.tree.parent_of(log_call);
    while let Some(c) = cur {
        match f.tree.k(c) {
            K::If => {
                let Some(cond) = f.tree.child(c, K::Condition).and_then(|x| f.tree.first_child(x)) else { return true };
                return check_logging_condition(f, cond, log_call, name, args, times, out);
            }
            K::WhenEntry => {
                let mut within = false;
                for cond in f.tree.children(c) {
                    let value = match f.tree.k(cond) {
                        K::WhenConditionExpr => f.tree.first_child(cond),
                        K::WhenConditionInRange | K::WhenConditionIsPattern => Some(cond),
                        _ => None,
                    };
                    if let Some(v) = value {
                        within = check_logging_condition(f, v, log_call, name, args, times, out) || within;
                    }
                }
                return within;
            }
            K::Call
            | K::SecondaryConstructor
            | K::PrimaryConstructor
            | K::PropertyAccessor
            | K::ClassInitializer
            | K::Class
            | K::ObjectDeclaration
            | K::EnumEntry => return false,
            K::Fun if !is_local_fun(f, c) => return false,
            K::Property if !is_local(f, c) => return false,
            _ => {}
        }
        cur = f.tree.parent_of(c);
    }
    false
}

/// A function that is not a method: local, or anonymous.
fn is_local_fun(f: &KtFile, fun: u32) -> bool {
    f.name(fun).is_none() || !matches!(f.tree.parent_of(fun).map(|p| f.tree.k(p)), Some(K::File) | Some(K::ClassBody) | None)
}

/// `checkLoggingCondition`.
fn check_logging_condition(f: &KtFile, expr: u32, log_call: u32, name: &[u8], args: &[u32], times: u32, out: &mut Sink) -> bool {
    // `findSelector`.
    let mut sel = expr;
    loop {
        match f.tree.k(sel) {
            K::DotQualified | K::SafeQualified => match f.tree.last_child(sel) {
                Some(s) => sel = s,
                None => break,
            },
            K::Parenthesized => match f.tree.first_child(sel) {
                Some(s) => sel = s,
                None => break,
            },
            _ => break,
        }
    }
    match f.tree.k(sel) {
        K::Call => {
            if callee_name(f, sel) == Some(IS_LOGGABLE) {
                check_tag_consistent(f, log_call, name, args, sel, times, out);
            }
            true
        }
        K::BoolConst => f.text(sel) != b"true",
        _ => true,
    }
}

/// `checkTagConsistent`.
fn check_tag_consistent(f: &KtFile, log_call: u32, name: &[u8], args: &[u32], is_loggable: u32, times: u32, out: &mut Sink) {
    // `valueArguments` includes trailing lambdas.
    let mut is_args: Vec<u32> = value_args(f, is_loggable).filter_map(|a| arg_expression(f, a)).collect();
    is_args.extend(f.tree.children(is_loggable).filter(|&c| f.tree.k(c) == K::LambdaArgument));
    if is_args.is_empty() || args.is_empty() {
        return;
    }
    let is_tag = is_args[0];
    let log_tag = if name == PRINTLN && args.len() > 1 { args[1] } else { args[0] };
    let name_str = String::from_utf8_lossy(name);

    // String literals are polyadic expressions in Kotlin UAST, so neither `areLiteralsEqual` nor
    // `areIdentifiersEqual` (null for a simple name) ever holds: the tags are the same only when
    // both resolve to the same declaration.
    if let (Some(a), Some(b)) = (tag_desc(f, is_tag), tag_desc(f, log_tag)) {
        let same = matches!((&a, &b), (Tag::Named(x, _), Tag::Named(y, _)) if x == y);
        if !same {
            report_times(
                out,
                times,
                &LOG_TAG_MISMATCH,
                is_loggable,
                f.span(log_tag).0,
                format!(
                    "Mismatched tags: the `{name_str}()` and `isLoggable()` calls typically should pass the same tag: `{}` versus `{}`",
                    a.text(),
                    b.text()
                ),
            );
        }
    }

    if name.len() != 1 || is_args.len() < 2 {
        return;
    }
    let Some(level) = log_level(f, is_args[1]) else { return };
    let expected = match name {
        b"d" => "DEBUG",
        b"e" => "ERROR",
        b"i" => "INFO",
        b"v" => "VERBOSE",
        b"w" => "WARN",
        _ => "",
    };
    if level == expected {
        return;
    }
    let Some(callee) = f.tree.first_child(log_call) else { return };
    report_times(
        out,
        times,
        &LOG_TAG_MISMATCH,
        is_loggable,
        f.span(callee).0,
        format!(
            "Mismatched logging levels: when checking `isLoggable` level `{level}`, the corresponding log call should be `Log.{}`, not `Log.{name_str}`",
            level[..1].to_ascii_lowercase()
        ),
    );
}

const LEVELS: &[&str] = &["VERBOSE", "DEBUG", "INFO", "WARN", "ERROR", "ASSERT"];

/// The name of the `android.util.Log` constant an expression refers to, if it does.
fn log_level(f: &KtFile, n: u32) -> Option<&'static str> {
    let (field, is_log) = match f.tree.k(n) {
        K::DotQualified => {
            let (r, s) = qualified_parts(f, n)?;
            if f.tree.k(s) != K::NameRef {
                return None;
            }
            let is_log = match f.tree.k(r) {
                K::NameRef => refers_to(f, f.text(r), "android.util.Log"),
                K::DotQualified => f.text(r) == b"android.util.Log",
                _ => false,
            };
            (f.text(s), is_log)
        }
        K::NameRef => {
            let t = f.text(n);
            let level = LEVELS.iter().find(|l| l.as_bytes() == t)?;
            let is_log = matches!(resolve(f, n, t), Res::Unknown) && refers_to(f, t, &format!("android.util.Log.{level}"));
            (t, is_log)
        }
        _ => return None,
    };
    if !is_log {
        return None;
    }
    LEVELS.iter().copied().find(|l| l.as_bytes() == field)
}

// --- names --------------------------------------------------------------------------------------

/// What a simple name refers to, as far as the file says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Res {
    /// A property of the file, a class, an object or a companion (not local).
    Prop(u32),
    /// A local `val`/`var` or destructuring entry.
    Local(u32),
    /// A parameter of a named function, constructor or accessor.
    FunParam(u32),
    /// A lambda's parameter (explicit), a loop variable or a `catch` parameter.
    OtherVar(u32),
    /// A primary constructor's parameter, or the implicit `it`, or a member of an outer class
    /// that is not visible: greenlight does not decide these.
    Unsure,
    /// Not declared in this file where the use could see it.
    Unknown,
}

fn decl_named(f: &KtFile, decl: u32, name: &[u8]) -> bool {
    f.name(decl) == Some(name)
}

/// Kotlin's scoping, from the use outwards.
fn resolve(f: &KtFile, at: u32, name: &[u8]) -> Res {
    let mut child = at;
    let mut cur = f.tree.parent_of(at);
    // Crossed a nested (not inner) class or a named object: the instance members of the classes
    // around it are not visible.
    let mut crossed = false;
    while let Some(a) = cur {
        match f.tree.k(a) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(a) {
                    if s == child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if decl_named(f, s, name) => found = Some(s),
                        K::DestructuringDeclaration => {
                            for e in f.tree.children(s) {
                                if f.tree.k(e) == K::DestructuringEntry && decl_named(f, e, name) {
                                    found = Some(e);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(s) = found {
                    return Res::Local(s);
                }
            }
            K::FunctionLiteral => match f.tree.child(a, K::ValueParameterList) {
                Some(list) => {
                    if let Some(p) = find_param(f, list, name) {
                        return Res::OtherVar(p);
                    }
                }
                None => {
                    if name == b"it" {
                        return Res::Unsure;
                    }
                }
            },
            K::Fun | K::SecondaryConstructor | K::PropertyAccessor => {
                if let Some(list) = f.tree.child(a, K::ValueParameterList) {
                    if let Some(p) = find_param(f, list, name) {
                        return if f.tree.k(a) == K::Fun && f.name(a).is_none() { Res::OtherVar(p) } else { Res::FunParam(p) };
                    }
                }
            }
            K::For => {
                if f.tree.k(child) == K::Body {
                    if let Some(p) = f.tree.child(a, K::ValueParameter) {
                        if decl_named(f, p, name) || destructures(f, p, name) {
                            return Res::OtherVar(p);
                        }
                    }
                }
            }
            K::Catch => {
                if let Some(list) = f.tree.child(a, K::ValueParameterList) {
                    if let Some(p) = find_param(f, list, name) {
                        return Res::OtherVar(p);
                    }
                }
            }
            K::When => {
                if let Some(s) = f.tree.first_child(a) {
                    if f.tree.k(s) == K::Property && s != child && decl_named(f, s, name) {
                        return Res::Local(s);
                    }
                }
            }
            K::ClassBody => {
                let owner = f.tree.parent_of(a);
                for m in f.tree.children(a) {
                    match f.tree.k(m) {
                        K::Property if decl_named(f, m, name) => {
                            // An object's members are visible from inside it alone.
                            return if crossed && owner.map_or(false, |o| f.tree.k(o) == K::Class) { Res::Unsure } else { Res::Prop(m) };
                        }
                        K::ObjectDeclaration if f.has_modifier(m, Soft::Companion) => {
                            if let Some(body) = f.tree.child(m, K::ClassBody) {
                                if let Some(p) = f.tree.children(body).find(|&p| f.tree.k(p) == K::Property && decl_named(f, p, name)) {
                                    return Res::Prop(p);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(o) = owner {
                    if f.tree.k(o) == K::Class {
                        if let Some(list) = f.tree.child(o, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList)) {
                            if find_param(f, list, name).is_some() {
                                return Res::Unsure;
                            }
                        }
                        if !f.has_modifier(o, Soft::Inner) {
                            crossed = true;
                        }
                    } else if f.tree.k(o) == K::ObjectDeclaration && f.tree.parent_of(o).map_or(true, |p| f.tree.k(p) != K::ObjectLiteral) {
                        crossed = true;
                    }
                }
            }
            K::File => {
                let top = f.tree.children(a).find(|&p| f.tree.k(p) == K::Property && decl_named(f, p, name));
                if let Some(p) = top {
                    // An explicit import of the name comes before the package's own declarations.
                    if imports(f).any(|i| !i.star && i.local_name() == name) {
                        return Res::Unknown;
                    }
                    return Res::Prop(p);
                }
            }
            _ => {}
        }
        child = a;
        cur = f.tree.parent_of(a);
    }
    Res::Unknown
}

fn find_param(f: &KtFile, list: u32, name: &[u8]) -> Option<u32> {
    f.tree.children(list).find(|&p| f.tree.k(p) == K::ValueParameter && (decl_named(f, p, name) || destructures(f, p, name)))
}

fn destructures(f: &KtFile, p: u32, name: &[u8]) -> bool {
    f.tree
        .child(p, K::DestructuringDeclaration)
        .map_or(false, |d| f.tree.children(d).any(|e| f.tree.k(e) == K::DestructuringEntry && decl_named(f, e, name)))
}

/// What a name or a qualified name (`Obj.NAME`, `Outer.NAME` of a companion, `this.NAME`) refers to.
fn resolve_expr(f: &KtFile, n: u32) -> Res {
    match f.tree.k(n) {
        K::NameRef => resolve(f, n, f.text(n)),
        K::DotQualified => {
            let Some((r, s)) = qualified_parts(f, n) else { return Res::Unsure };
            if f.tree.k(s) != K::NameRef {
                return Res::Unsure;
            }
            let name = f.text(s);
            match f.tree.k(r) {
                K::NameRef => {
                    let owner = f.text(r);
                    if resolve(f, r, owner) != Res::Unknown || imports(f).any(|i| !i.star && i.local_name() == owner) {
                        return Res::Unsure;
                    }
                    let Some(decl) = f
                        .tree
                        .children(0)
                        .find(|&d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration) && f.name(d) == Some(owner))
                    else {
                        return Res::Unsure;
                    };
                    let body = if f.tree.k(decl) == K::ObjectDeclaration {
                        f.tree.child(decl, K::ClassBody)
                    } else {
                        members(f, decl)
                            .find(|&m| f.tree.k(m) == K::ObjectDeclaration && f.has_modifier(m, Soft::Companion))
                            .and_then(|c| f.tree.child(c, K::ClassBody))
                    };
                    body.and_then(|b| f.tree.children(b).find(|&p| f.tree.k(p) == K::Property && decl_named(f, p, name)))
                        .map_or(Res::Unsure, Res::Prop)
                }
                K::This if f.tree.first_child(r).is_none() => {
                    // `this` is the innermost class's, unless a lambda (maybe with a receiver) or
                    // an extension function comes first.
                    let mut cur = f.tree.parent_of(n);
                    while let Some(c) = cur {
                        match f.tree.k(c) {
                            K::Lambda | K::PropertyAccessor => return Res::Unsure,
                            K::Fun if f.name(c).is_none() || receiver_type(f, c).is_some() => return Res::Unsure,
                            K::ClassBody => {
                                return f
                                    .tree
                                    .children(c)
                                    .find(|&p| f.tree.k(p) == K::Property && decl_named(f, p, name))
                                    .map_or(Res::Unsure, Res::Prop);
                            }
                            _ => {}
                        }
                        cur = f.tree.parent_of(c);
                    }
                    Res::Unsure
                }
                _ => Res::Unsure,
            }
        }
        _ => Res::Unsure,
    }
}

/// The name lint's `tryResolveNamed()` gives a declaration: a field's name, or for a property
/// accessed through its getter (public, not `const`, not `@JvmField`) the getter's name.
fn display(f: &KtFile, r: Res) -> Option<String> {
    let decl = match r {
        Res::Prop(p) => p,
        Res::Local(d) | Res::FunParam(d) | Res::OtherVar(d) => return f.name(d).map(|n| String::from_utf8_lossy(n).into_owned()),
        Res::Unsure | Res::Unknown => return None,
    };
    let name = f.name(decl)?;
    // JvmAbi.getterName.
    if is_field(f, decl)? || (name.len() > 2 && name.starts_with(b"is") && !name[2].is_ascii_lowercase()) {
        return Some(String::from_utf8_lossy(name).into_owned());
    }
    let mut s = String::from("get");
    s.push(name[0].to_ascii_uppercase() as char);
    s.push_str(&String::from_utf8_lossy(&name[1..]));
    Some(s)
}

/// Whether a reference to the property resolves to its field (`const`, `@JvmField`, private)
/// rather than to its getter. `None` for what greenlight does not decide: other annotations (which
/// may rename the getter, `@get:JvmName`), custom accessors.
fn is_field(f: &KtFile, decl: u32) -> Option<bool> {
    let mut field = f.has_modifier(decl, Soft::Const) || f.has_modifier(decl, Soft::Private);
    for a in f.annotations(decl) {
        if f.annotation_name(a) == b"JvmField" {
            field = true;
        } else {
            return None;
        }
    }
    if f.tree.child(decl, K::PropertyAccessor).is_some() {
        return None;
    }
    Some(field)
}

// --- tags compared --------------------------------------------------------------------------------

enum Tag {
    /// Does not resolve; lint shows `asRenderString()`.
    Lit(String),
    /// Resolves to this declaration, shown by name.
    Named(u32, String),
}

impl Tag {
    fn text(&self) -> &str {
        match self {
            Tag::Lit(s) | Tag::Named(_, s) => s,
        }
    }
}

/// A tag as `checkTagConsistent` sees it, when greenlight can tell.
fn tag_desc(f: &KtFile, n: u32) -> Option<Tag> {
    match f.tree.k(n) {
        K::StringTemplate => {
            // `asRenderString()` of the template: its operands joined with ` + `.
            let raw = f.text(n).starts_with(b"\"\"\"");
            let mut parts: Vec<String> = Vec::new();
            for e in f.tree.children(n) {
                match f.tree.k(e) {
                    K::LiteralStringEntry => {
                        let t = f.text(e);
                        if t == b"$" || (raw && t.iter().any(|&b| b == b'\n' || b == b'\\' || b == b'"')) {
                            return None;
                        }
                        parts.push(format!("\"{}\"", String::from_utf8_lossy(t)));
                    }
                    K::EscapeStringEntry => parts.push(format!("\"{}\"", String::from_utf8_lossy(f.text(e)))),
                    K::ShortTemplateEntry if f.text(e) != b"$this" => parts.push(String::from_utf8_lossy(&f.text(e)[1..]).into_owned()),
                    _ => return None,
                }
            }
            match parts.len() {
                0 => Some(Tag::Lit("\"\"".to_string())),
                // A template of a single `$name` is not shown to be rendered this way.
                1 if f.tree.k(f.tree.first_child(n)?) == K::ShortTemplateEntry => None,
                _ => Some(Tag::Lit(parts.join(" + "))),
            }
        }
        K::NameRef | K::DotQualified => {
            let r = resolve_expr(f, n);
            let key = match r {
                Res::Prop(d) | Res::Local(d) | Res::FunParam(d) | Res::OtherVar(d) => d,
                _ => return None,
            };
            Some(Tag::Named(key, display(f, r)?))
        }
        _ => None,
    }
}

// --- values ----------------------------------------------------------------------------------------

/// A value lint's `ConstantEvaluator` (with unknowns allowed) computes.
#[derive(Clone, Debug)]
enum Val {
    Str(String),
    Int(i32),
    Char(char),
    /// Unknown: dropped from a `+` of strings.
    Null,
}

const ARRAY_CALLS: &[&[u8]] = &[
    b"arrayOf",
    b"arrayOfNulls",
    b"Array",
    b"intArrayOf",
    b"longArrayOf",
    b"shortArrayOf",
    b"byteArrayOf",
    b"charArrayOf",
    b"floatArrayOf",
    b"doubleArrayOf",
    b"booleanArrayOf",
    b"IntArray",
    b"LongArray",
    b"ShortArray",
    b"ByteArray",
    b"CharArray",
    b"FloatArray",
    b"DoubleArray",
    b"BooleanArray",
];

/// `ConstantEvaluator.evaluateString(…, allowUnknown = true)`, for what greenlight can follow.
/// `None`: greenlight cannot tell what lint computes.
fn eval(f: &KtFile, n: u32, depth: u32) -> Option<Val> {
    if depth > 16 {
        return None;
    }
    match f.tree.k(n) {
        K::Parenthesized => eval(f, f.tree.first_child(n)?, depth),
        K::StringTemplate => {
            let mut vals = Vec::new();
            for e in f.tree.children(n) {
                vals.push(match f.tree.k(e) {
                    K::LiteralStringEntry => Val::Str(String::from_utf8_lossy(f.text(e)).into_owned()),
                    K::EscapeStringEntry => Val::Str(unescape(f.text(e))?.to_string()),
                    K::ShortTemplateEntry => {
                        let name = &f.text(e)[1..];
                        if name == b"this" {
                            return None;
                        }
                        eval_res(f, e, resolve(f, e, name), depth)?
                    }
                    K::LongTemplateEntry => eval(f, f.tree.first_child(e)?, depth)?,
                    _ => return None,
                });
            }
            // A raw string's lines are separate entries in the compiler's tree: one greenlight entry
            // can be several operands, but only when it holds a line break or a backslash, and
            // joining strings gives the same either way.
            match vals.len() {
                0 => Some(Val::Str(String::new())),
                1 => vals.pop(),
                _ => plus(&vals),
            }
        }
        K::Binary => {
            if f.op_kind(n) != T::Plus {
                return None;
            }
            let l = eval(f, f.tree.first_child(n)?, depth)?;
            let r = eval(f, f.tree.last_child(n)?, depth)?;
            plus(&[l, r])
        }
        K::NameRef => eval_res(f, n, resolve(f, n, f.text(n)), depth),
        K::DotQualified => {
            let (r, s) = qualified_parts(f, n)?;
            match f.tree.k(s) {
                K::NameRef => match resolve_expr(f, n) {
                    p @ Res::Prop(_) => eval_res(f, n, p, depth),
                    _ => None,
                },
                K::Call => {
                    if matches!(callee_name(f, s), Some(b"trimIndent") | Some(b"trimMargin") | Some(b"format")) {
                        return None;
                    }
                    // UAST's own evaluation of a call on a value that is not constant.
                    (constness(f, r, 0) == Some(false)).then_some(Val::Null)
                }
                _ => None,
            }
        }
        K::Call => {
            let name = callee_name(f, n)?;
            if ARRAY_CALLS.contains(&name) {
                return None;
            }
            Some(Val::Null)
        }
        K::IntConst => {
            let t = f.text(n);
            if t.is_empty() || !t.iter().all(u8::is_ascii_digit) || (t.len() > 1 && t[0] == b'0') {
                return None;
            }
            std::str::from_utf8(t).ok()?.parse::<i32>().ok().map(Val::Int)
        }
        K::CharConst => {
            let t = std::str::from_utf8(f.text(n)).ok()?;
            let inner = t.strip_prefix('\'')?.strip_suffix('\'')?;
            let mut cs = inner.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if c != '\\' && (c as u32) <= 0xFFFF => Some(Val::Char(c)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The value of what a name (at `at`) refers to.
fn eval_res(f: &KtFile, at: u32, r: Res, depth: u32) -> Option<Val> {
    match r {
        // `findLastValue` finds nothing for a parameter, which has no initializer.
        Res::FunParam(_) => Some(Val::Null),
        Res::Prop(p) => {
            // `valueFromProperty`: a `val` with neither getter nor setter, by its initializer.
            if f.tree.child(p, K::PropertyAccessor).is_some() {
                return None;
            }
            if f.own_token(p, T::Var).is_some() {
                return Some(Val::Null);
            }
            match initializer(f, p) {
                Some(init) => eval(f, init, depth + 1),
                None => Some(Val::Null),
            }
        }
        Res::Local(p) => {
            // `findLastValue`: a local `val`'s last value is its initializer. greenlight follows it
            // only within the same function body (no lambda or local declaration between), and
            // not when an enclosing `if` tests the variable (`surroundedByVariableCheck`).
            if f.tree.k(p) != K::Property || f.own_token(p, T::Var).is_some() || f.tree.child(p, K::PropertyDelegate).is_some() {
                return None;
            }
            let block = f.tree.parent_of(p)?;
            let name = f.name(p)?;
            let mut cur = f.tree.parent_of(at);
            while let Some(c) = cur {
                if c == block {
                    break;
                }
                match f.tree.k(c) {
                    K::Lambda | K::Fun | K::Class | K::ObjectDeclaration | K::PropertyAccessor => return None,
                    _ => {}
                }
                cur = f.tree.parent_of(c);
            }
            let mut cur = f.tree.parent_of(at);
            while let Some(c) = cur {
                if f.tree.k(c) == K::If {
                    if let Some(cond) = f.tree.child(c, K::Condition) {
                        let (s, e) = f.span(cond);
                        let inside = f.span(at).0 >= s && f.span(at).0 < e;
                        let mentions = f.tree.descendants(cond).any(|d| match f.tree.k(d) {
                            K::NameRef => f.text(d) == name,
                            K::ShortTemplateEntry => &f.text(d)[1..] == name,
                            _ => false,
                        });
                        if mentions && !inside {
                            return None;
                        }
                    }
                }
                cur = f.tree.parent_of(c);
            }
            eval(f, initializer(f, p)?, depth + 1)
        }
        // A lambda's parameter, a declaration elsewhere, …: not followed.
        _ => None,
    }
}

/// `ArgList.plus(allowUnknown = true)`.
fn plus(vals: &[Val]) -> Option<Val> {
    if vals.iter().all(|v| matches!(v, Val::Int(_))) {
        let mut sum = 0i32;
        for v in vals {
            if let Val::Int(i) = v {
                sum = sum.wrapping_add(*i);
            }
        }
        return Some(Val::Int(sum));
    }
    if !vals.iter().any(|v| matches!(v, Val::Str(_))) {
        // No string: numbers and chars added as numbers, which greenlight does not model.
        return if vals.iter().any(|v| matches!(v, Val::Char(_) | Val::Int(_))) { None } else { Some(Val::Null) };
    }
    let mut s = String::new();
    for v in vals {
        match v {
            Val::Str(x) => s.push_str(x),
            Val::Int(i) => s.push_str(&i.to_string()),
            Val::Char(c) => s.push(*c),
            Val::Null => {}
        }
    }
    Some(Val::Str(s))
}

fn unescape(e: &[u8]) -> Option<char> {
    match e {
        b"\\t" => Some('\t'),
        b"\\b" => Some('\u{8}'),
        b"\\n" => Some('\n'),
        b"\\r" => Some('\r'),
        b"\\'" => Some('\''),
        b"\\\"" => Some('"'),
        b"\\\\" => Some('\\'),
        b"\\$" => Some('$'),
        _ if e.len() == 6 && e.starts_with(b"\\u") => {
            let v = u32::from_str_radix(std::str::from_utf8(&e[2..]).ok()?, 16).ok()?;
            // A lone surrogate is not a `char`; greenlight leaves such a tag out.
            char::from_u32(v)
        }
        _ => None,
    }
}

// --- "performs work" -------------------------------------------------------------------------------

/// Whether the Kotlin compiler would evaluate an expression to a constant (what UAST's
/// `evaluate()` answers for a string template or a `+`): `Some(false)` when some operand surely is
/// not constant (a parameter, a call on such a value, a function call, `this`). A non-`const`
/// `val` is sometimes treated as constant and sometimes not, so it is undecided.
fn constness(f: &KtFile, n: u32, depth: u32) -> Option<bool> {
    if depth > 16 {
        return None;
    }
    let combine = |parts: &mut dyn Iterator<Item = Option<bool>>| -> Option<bool> {
        let mut unsure = false;
        for p in parts {
            match p {
                Some(false) => return Some(false),
                None => unsure = true,
                Some(true) => {}
            }
        }
        if unsure {
            None
        } else {
            Some(true)
        }
    };
    match f.tree.k(n) {
        K::IntConst | K::FloatConst | K::CharConst | K::BoolConst => Some(true),
        K::Parenthesized => constness(f, f.tree.first_child(n)?, depth),
        K::StringTemplate => combine(&mut f.tree.children(n).map(|e| match f.tree.k(e) {
            K::LiteralStringEntry | K::EscapeStringEntry => Some(true),
            K::ShortTemplateEntry => {
                let name = &f.text(e)[1..];
                if name == b"this" {
                    Some(false)
                } else {
                    res_constness(f, resolve(f, e, name))
                }
            }
            K::LongTemplateEntry => f.tree.first_child(e).and_then(|x| constness(f, x, depth + 1)),
            _ => None,
        })),
        K::Binary => {
            if f.op_kind(n) != T::Plus {
                return None;
            }
            let (l, r) = (f.tree.first_child(n)?, f.tree.last_child(n)?);
            combine(&mut [constness(f, l, depth + 1), constness(f, r, depth + 1)].into_iter())
        }
        K::NameRef => res_constness(f, resolve(f, n, f.text(n))),
        K::DotQualified | K::SafeQualified => {
            let (r, s) = qualified_parts(f, n)?;
            match f.tree.k(s) {
                K::NameRef if f.tree.k(n) == K::DotQualified => match resolve_expr(f, n) {
                    Res::Prop(p) if f.has_modifier(p, Soft::Const) => Some(true),
                    _ => None,
                },
                K::Call => (constness(f, r, depth + 1) == Some(false)).then_some(false),
                _ => None,
            }
        }
        K::Call => Some(false),
        K::This => Some(false),
        _ => None,
    }
}

fn res_constness(f: &KtFile, r: Res) -> Option<bool> {
    match r {
        Res::Prop(p) if f.has_modifier(p, Soft::Const) => Some(true),
        Res::FunParam(_) | Res::OtherVar(_) => Some(false),
        _ => None,
    }
}

/// `performsWork(argument)`. `None`: greenlight cannot tell.
fn performs_work(f: &KtFile, n: u32) -> Option<bool> {
    match f.tree.k(n) {
        // In Kotlin UAST even a plain string literal is a polyadic expression: it performs no
        // work when it evaluates to a constant.
        K::StringTemplate => constness(f, n, 0).map(|c| !c),
        K::Binary => {
            if f.op_kind(n) != T::Plus {
                return None;
            }
            constness(f, n, 0).map(|c| !c)
        }
        K::NameRef => Some(false),
        K::Parenthesized => performs_work(f, f.tree.first_child(n)?),
        K::DotQualified | K::SafeQualified => {
            let (r, s) = qualified_parts(f, n)?;
            match f.tree.k(s) {
                // A property: no work if it is constant or resolves to a field (`const`,
                // `@JvmField`, private); through a getter it is a call.
                K::NameRef if f.tree.k(n) == K::DotQualified => match resolve_expr(f, n) {
                    Res::Prop(p) => is_field(f, p).map(|field| !field),
                    _ => None,
                },
                K::Call => (constness(f, r, 0) == Some(false)).then_some(true),
                _ => None,
            }
        }
        K::IntConst | K::FloatConst | K::CharConst | K::BoolConst | K::Null => Some(false),
        _ => Some(true),
    }
}

/// One report per UAST visit of the call.
fn report_times(out: &mut Sink, times: u32, issue: &'static RuleMeta, node: u32, off: u32, msg: String) {
    for _ in 1..times {
        out.report(issue, node, off, msg.clone());
    }
    out.report(issue, node, off, msg);
}
