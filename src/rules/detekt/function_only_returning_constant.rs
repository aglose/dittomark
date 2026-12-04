//! detekt `FunctionOnlyReturningConstant` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/FunctionOnlyReturningConstant.kt
//! Default options: {"ignoreOverridableFunction": true, "ignoreActualFunction": true, "excludedFunctions": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "FunctionOnlyReturningConstant",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_overridable_function: bool,
    ignore_actual_function: bool,
    excluded_functions: Vec<Glob>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_overridable_function: true, ignore_actual_function: true, excluded_functions: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `pathGlobToRegex`: `.` is a literal dot, `*` is `.*`, `?` is `.`, and whatever else the
/// pattern holds goes to the regex engine as it is. A pattern of nothing but literals and those
/// two wildcards is matched here without building anything; any other is compiled as detekt
/// compiles it.
enum Glob {
    Simple(String),
    Regex(Regex),
}

impl Glob {
    fn new(pattern: &str) -> Option<Glob> {
        if !pattern.contains(|c| matches!(c, '\\' | '^' | '$' | '|' | '+' | '(' | ')' | '[' | ']' | '{' | '}')) {
            return Some(Glob::Simple(pattern.to_string()));
        }
        // `None`: a pattern `java.util.regex` does not compile.
        Regex::new(&pattern.replace('.', "\\.").replace('*', ".*").replace('?', ".")).ok().map(Glob::Regex)
    }

    fn matches(&self, text: &str) -> bool {
        match self {
            Glob::Simple(p) => wildcard(p.as_bytes(), text.as_bytes()),
            Glob::Regex(r) => r.matches(text),
        }
    }
}

/// `*` any run of characters, `?` any one character, everything else itself; the whole text.
fn wildcard(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    loop {
        if pi < p.len() && p[pi] == b'*' {
            star = Some((pi + 1, si));
            pi += 1;
        } else if si < s.len() && pi < p.len() && (p[pi] == s[si] || (p[pi] == b'?' && (s[si] & 0xC0) != 0x80)) {
            // `?` is one character: step over the rest of its bytes.
            if p[pi] == b'?' {
                si += 1;
                while si < s.len() && (s[si] & 0xC0) == 0x80 {
                    si += 1;
                }
            } else {
                si += 1;
            }
            pi += 1;
        } else if si == s.len() && pi == p.len() {
            return true;
        } else if let Some((sp, ss)) = star {
            if ss >= s.len() {
                return false;
            }
            // Let the last `*` take one more character.
            let mut ns = ss + 1;
            while ns < s.len() && (s[ns] & 0xC0) == 0x80 {
                ns += 1;
            }
            star = Some((sp, ns));
            pi = sp;
            si = ns;
        } else {
            return false;
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_overridable_function = cfg.bool("ignoreOverridableFunction", true);
        self.ignore_actual_function = cfg.bool("ignoreActualFunction", true);
        // A pattern that does not compile after glob translation fails detekt's run.
        self.excluded_functions = cfg
            .list("excludedFunctions", &[])
            .iter()
            .filter_map(|p| {
                let g = Glob::new(p);
                if g.is_none() {
                    cfg.invalid("excludedFunctions", format!("`{p}` is not a valid pattern"));
                }
                g
            })
            .collect();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The cheapest question first: most functions do not return a constant.
        let Some(body) = body_expression(f, n) else { return };
        if !is_constant(f, body) && !returns_constant(f, body) {
            return;
        }
        if self.ignore_overridable_function {
            if is_override(f, n) || f.has_modifier(n, Soft::Open) {
                return;
            }
            // `containingClass()` is the nearest enclosing `KtClass`, however far out, and an
            // enum entry is a `KtClass` too: a function in an interface's companion object is in
            // the interface, one in an enum entry of an enum nested in an interface is not.
            if tree.ancestor(n, &[K::Class, K::EnumEntry]).map_or(false, |c| tree.k(c) == K::Class && is_interface(f, c)) {
                return;
            }
        }
        if self.ignore_actual_function && f.has_modifier(n, Soft::Actual) {
            return;
        }
        let name = f.name(n).map(|b| std::str::from_utf8(b).unwrap_or(""));
        if let Some(name) = name {
            if self.excluded_functions.iter().any(|g| g.matches(name)) {
                return;
            }
        }
        // `nameAsSafeName` of an anonymous function is the compiler's placeholder.
        let msg = format!("{} is returning a constant. Prefer declaring a constant instead.", name.unwrap_or("<no name provided>"));
        match name {
            Some(_) => out.name(f, n, msg),
            // `Entity.atName` falls back to the function itself, which in the compiler's tree
            // begins at the comments bound to it.
            None => out.at(n, psi_start(f, n), msg),
        }
    }
}

/// A `KtConstantExpression`, or a string without `$` templates.
fn is_constant(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null => true,
        K::StringTemplate => !f.tree.children(e).any(|c| matches!(f.tree.k(c), K::ShortTemplateEntry | K::LongTemplateEntry)),
        _ => false,
    }
}

/// detekt's `bodyExpression.children.singleOrNull() as? KtReturnExpression`, returning a constant.
/// It is meant for `{ return 1 }` but asks any body for its only child, so `= (return 1)` passes
/// too.
fn returns_constant(f: &KtFile, body: u32) -> bool {
    let tree = f.tree;
    let Some(ret) = tree.first_child(body) else { return false };
    if tree.k(ret) != K::Return || psi_child_count(f, body) != 1 {
        return false;
    }
    let Some(value) = tree.children(ret).find(|&c| tree.k(c) != K::LabelQualifier) else { return false };
    if !is_constant(f, value) {
        return false;
    }
    // A doc comment is an element of the compiler's tree, not a leaf: one lying loose in the body
    // is a second child, and then the `return` is not the single one.
    let (start, end) = f.span(body);
    let (ret_start, ret_end) = f.span(ret);
    let comments = &f.lexed.comments;
    let first = comments.partition_point(|c| c.start < start);
    !comments[first..]
        .iter()
        .take_while(|c| c.start < end)
        .any(|c| c.kind == CommentKind::KDoc && !(c.start >= ret_start && c.end <= ret_end))
}
