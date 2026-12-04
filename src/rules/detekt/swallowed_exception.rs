//! detekt `SwallowedException` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/SwallowedException.kt
//! Default options: {"ignoredExceptionTypes": ["InterruptedException", "MalformedURLException", "NumberFormatException", "ParseException"], "allowedExceptionNameRegex": "_|(ignore|expected).*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SwallowedException",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignored_exception_types: Vec<String>,
    /// `None` when the pattern uses syntax lintel's matcher does not have: no name is allowed then.
    allowed_exception_name: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignored_exception_types: Vec::new(), allowed_exception_name: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "The caught exception is swallowed. The original exception could be lost.";

/// Kotlin's `contains(other, ignoreCase = true)`: Java's `regionMatches`, which compares char by
/// char, each upper-cased and then lower-cased.
fn contains_ignore_case(hay: &[u8], needle: &str) -> bool {
    let needle_bytes = needle.as_bytes();
    if needle_bytes.is_empty() {
        return true;
    }
    if hay.is_ascii() && needle_bytes.is_ascii() {
        return hay.len() >= needle_bytes.len() && hay.windows(needle_bytes.len()).any(|w| w.eq_ignore_ascii_case(needle_bytes));
    }
    let Ok(hay) = std::str::from_utf8(hay) else { return false };
    fn fold(c: char) -> char {
        let mut up = c.to_uppercase();
        let c = match (up.next(), up.next()) {
            (Some(u), None) => u,
            _ => c,
        };
        let mut low = c.to_lowercase();
        match (low.next(), low.next()) {
            (Some(l), None) => l,
            _ => c,
        }
    }
    hay.char_indices().any(|(i, _)| {
        let mut h = hay[i..].chars();
        needle.chars().all(|n| h.next().map_or(false, |c| c == n || fold(c) == fold(n)))
    })
}

/// The text of a `KtNameReferenceExpression`, for the nodes that are or hold one in the
/// compiler's tree: a name (in an expression or in a type), the name of a named argument, the
/// name after the `$` of a string template (`"$e"`), and the `this` or `super` inside a this- or
/// super-expression.
#[inline]
fn name_reference_text<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    match f.tree.k(n) {
        K::NameRef | K::ValueArgumentName => Some(f.text(n)),
        K::ShortTemplateEntry => f.text(n).get(1..),
        K::This => Some(b"this"),
        K::Super => Some(b"super"),
        _ => None,
    }
}

/// What a reference in a thrown expression says about the caught exception.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// It has nothing to do with it.
    Unrelated,
    /// Only something read from the exception is passed on: `e.message`, with a dot, and not as
    /// the thrown expression itself.
    Part,
    /// The exception itself (or `e?.message`, which detekt does not count as a part).
    Whole,
}

impl Rule {
    /// `isExceptionUnused`: no name in the body is the parameter's, or one of the ignored types'.
    fn is_unused(&self, f: &KtFile, body: u32, name: Option<&[u8]>) -> bool {
        !f.tree.descendants(body).any(|d| match name_reference_text(f, d) {
            Some(text) => Some(text) == name || self.ignored_exception_types.iter().any(|t| t.as_bytes() == text),
            None => false,
        })
    }
}

/// `findReferenceInVariable`: the first property of that name in the reference's block, then in
/// each block around it up to the catch body, whose initializer is the exception or starts from
/// it.
fn use_through_variable(f: &KtFile, reference: u32, variable: &[u8], name: Option<&[u8]>, catch_body: u32) -> Use {
    let tree = f.tree;
    let mut block = strict_parent(f, reference, K::Block);
    while let Some(b) = block {
        // Only the first property of that name in the block counts, wherever it is declared
        // (before or after the reference, or inside a nested lambda).
        let property = tree.descendants(b).find(|&p| tree.k(p) == K::Property && f.name(p) == Some(variable));
        if let Some(init) = property.and_then(|p| initializer(f, p)) {
            if tree.k(init) == K::DotQualified {
                if tree.first_child(init).map(|r| f.text(r)) == name {
                    return Use::Part;
                }
            } else if Some(f.text(init)) == name {
                return Use::Whole;
            }
        }
        if b == catch_body {
            break;
        }
        block = strict_parent(f, b, K::Block);
    }
    Use::Unrelated
}

/// `isExceptionSwallowed`: some `throw` in the body mentions the exception, directly or through
/// a variable, and every mention passes on only a part of it.
fn is_swallowed(f: &KtFile, body: u32, name: Option<&[u8]>) -> bool {
    let tree = f.tree;
    tree.descendants(body).any(|throw| {
        if tree.k(throw) != K::Throw {
            return false;
        }
        let refs = tree.descendants(throw);
        let mut any = false;
        for r in refs.clone() {
            let Some(text) = name_reference_text(f, r) else { continue };
            let used = if Some(text) == name {
                // `getQualifiedExpressionForReceiverOrThis()` must be a dot-qualified expression
                // that is not what is thrown.
                match tree.parent_of(r) {
                    Some(q) if tree.k(q) == K::DotQualified && tree.k(r) == K::NameRef && tree.first_child(q) == Some(r) => {
                        if tree.parent_of(q).map(|p| tree.k(p)) == Some(K::Throw) {
                            Use::Whole
                        } else {
                            Use::Part
                        }
                    }
                    _ => Use::Whole,
                }
            } else {
                // detekt remembers, per name, the first reference that led to the exception, and
                // gives every later reference of that name the same answer, whatever block it
                // is in.
                let mut found = Use::Unrelated;
                for earlier in refs.start..r {
                    if name_reference_text(f, earlier) == Some(text) {
                        found = use_through_variable(f, earlier, text, name, body);
                        if found != Use::Unrelated {
                            break;
                        }
                    }
                }
                if found == Use::Unrelated {
                    found = use_through_variable(f, r, text, name, body);
                }
                found
            };
            match used {
                Use::Whole => return false,
                Use::Part => any = true,
                Use::Unrelated => {}
            }
        }
        any
    })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignored_exception_types = cfg
            .list("ignoredExceptionTypes", &["InterruptedException", "MalformedURLException", "NumberFormatException", "ParseException"])
            .iter()
            .map(|t| {
                let t = t.strip_prefix('*').unwrap_or(t);
                t.strip_suffix('*').unwrap_or(t).to_string()
            })
            .collect();
        self.allowed_exception_name = Regex::new(&cfg.str("allowedExceptionNameRegex", "_|(ignore|expected).*")).ok();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Catch]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `catchParameter`: the parameter, if there is exactly one.
        let Some(list) = tree.child(n, K::ValueParameterList) else { return };
        let mut params = tree.children(list).filter(|&p| tree.k(p) == K::ValueParameter);
        let (Some(param), None) = (params.next(), params.next()) else { return };
        let name = f.name(param);
        // An ignored type is one whose name occurs anywhere in the type as written, in any case.
        if let Some(ty) = tree.child(param, K::TypeReference) {
            let ty = f.text(ty);
            if self.ignored_exception_types.iter().any(|t| contains_ignore_case(ty, t)) {
                return;
            }
        }
        let unused_or_swallowed = match tree.child(n, K::Block) {
            None => true,
            Some(body) => self.is_unused(f, body, name) || is_swallowed(f, body, name),
        };
        if !unused_or_swallowed {
            return;
        }
        // The name is matched last: most catch clauses use their exception and end above.
        if let (Some(re), Some(name)) = (&self.allowed_exception_name, name) {
            if std::str::from_utf8(name).map_or(false, |name| re.matches(name)) {
                return;
            }
        }
        out.at(param, parameter_start(f, param), MSG);
    }
}

/// Where the compiler's tree says a parameter starts: at its doc comment, if it has one (plain
/// comments are not bound to parameters).
fn parameter_start(f: &KtFile, param: u32) -> u32 {
    let first = f.span(param).0;
    let t = f.tree.tok_start[param as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    comments[lo..hi].iter().rev().find(|c| c.kind == CommentKind::KDoc).map_or(first, |c| c.start)
}
