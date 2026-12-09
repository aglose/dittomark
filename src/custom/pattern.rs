//! Code patterns: Kotlin with holes, matched against greenlight's tree.
//!
//! A pattern is Kotlin source in which `$NAME` stands for any one node (an expression, a name, a
//! type, a statement, an argument) and `$$$NAME` for any run of siblings (arguments, parameters,
//! statements, members), with `$_` and `$$$` as anonymous holes. The same name used twice must
//! match the same text both times.
//!
//! ```text
//! runCatching($$$)                 a call of runCatching, any arguments or trailing lambda
//! $X == null                       a comparison with null; $X is the other side
//! @Composable fun $F($$$) { $$$ }  a composable function with a block body
//! LaunchedEffect(Unit) { $$$ }
//! val $V = mutableStateOf($$$)
//! ```
//!
//! The pattern is parsed by greenlight's own parser, so it means what the same text means in a file:
//! there is no second grammar to learn. Matching walks the pattern's tree against a node of the
//! file's tree, kind by kind and token by token, ignoring layout and comments. Declarations match
//! leniently: what a declaration pattern leaves out (modifiers, annotations, a return type, a
//! body, parameters' defaults) may be anything, so `fun $F($$$)` is every function. A call pattern
//! whose arguments are just `$$$` matches the call however it passes its arguments, trailing
//! lambda included. Everything else matches exactly.
//!
//! Only nodes of the pattern's own root kind are ever tried (the engine dispatches by kind), and
//! a try fails at the first token that differs, so a pattern rule costs almost nothing on code it
//! does not match.

use crate::kotlin::{KtFile, KtWorkspace, K, T};

/// The prefix the parser sees in place of `$`, `$$$`.
const ONE: &str = "__greenlight_one_";
const MANY: &str = "__greenlight_many_";

pub struct Pattern {
    /// The pattern's own source, as rewritten for the parser, and its tree.
    src: Vec<u8>,
    ws: KtWorkspace,
    /// The nodes the pattern consists of: one, or several statements in a row.
    roots: Vec<u32>,
    /// The kind a target node must have to be tried.
    pub root_kind: K,
    /// The pattern as written, for messages.
    pub text: String,
}

/// What a match bound to each name.
#[derive(Default, Clone, Debug)]
pub struct Bindings {
    /// (name, first node, last node) in the target; one node for `$X`, a run for `$$$X` (where an
    /// empty run is (name, u32::MAX, u32::MAX)).
    pub vars: Vec<(String, u32, u32)>,
}

impl Bindings {
    pub fn get(&self, name: &str) -> Option<(u32, u32)> {
        self.vars.iter().find(|(n, _, _)| n == name).map(|&(_, a, b)| (a, b))
    }

    /// The source text a name is bound to.
    pub fn text<'a>(&self, f: &KtFile<'a>, name: &str) -> Option<&'a str> {
        let (a, b) = self.get(name)?;
        if a == u32::MAX {
            return Some("");
        }
        let (s, _) = f.span(a);
        let (_, e) = f.span(b);
        std::str::from_utf8(&f.src[s as usize..e as usize]).ok()
    }
}

/// How the holes of a pattern look once rewritten, and back.
fn rewrite(pattern: &str) -> String {
    let b = pattern.as_bytes();
    let mut out = String::with_capacity(pattern.len() + 32);
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            let many = b[i..].starts_with(b"$$$");
            let start = if many { i + 3 } else { i + 1 };
            let mut j = start;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            let name = &pattern[start..j];
            // `$` not followed by a name (and not `$$$`) is left alone, e.g. inside a string.
            if many || !name.is_empty() {
                out.push_str(if many { MANY } else { ONE });
                out.push_str(if name.is_empty() || name == "_" { "_" } else { name });
                i = j;
                continue;
            }
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

/// A hole in the pattern: its name and whether it takes a run of siblings.
fn hole(text: &[u8]) -> Option<(&str, bool)> {
    let s = std::str::from_utf8(text).ok()?;
    if let Some(n) = s.strip_prefix(ONE) {
        return valid_name(n).then_some((n, false));
    }
    if let Some(n) = s.strip_prefix(MANY) {
        return valid_name(n).then_some((n, true));
    }
    None
}

fn valid_name(n: &str) -> bool {
    !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Node kinds that match leniently: the target may have children and tokens the pattern leaves out.
fn lenient(k: K) -> bool {
    matches!(
        k,
        K::File
            | K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::PropertyAccessor
            | K::TypeAlias
            | K::PrimaryConstructor
            | K::SecondaryConstructor
            | K::ClassInitializer
            | K::EnumEntry
            | K::ValueParameter
            | K::TypeParameter
            | K::ModifierList
            | K::FunctionLiteral
            | K::ClassBody
            | K::DestructuringDeclaration
    )
}

impl Pattern {
    /// Compile a pattern. It is tried as statements (inside a function body), then as a member of
    /// a class, then as a whole file; the first reading without syntax errors is taken.
    pub fn new(pattern: &str) -> Result<Pattern, String> {
        let body = rewrite(pattern.trim());
        let attempts: [(String, &[K]); 3] = [
            (format!("fun __greenlight_pattern() {{\n{body}\n}}\n"), &[K::Fun, K::Block]),
            (format!("class __GreenlightPattern {{\n{body}\n}}\n"), &[K::Class, K::ClassBody]),
            (format!("{body}\n"), &[]),
        ];
        for (src, path) in attempts {
            let mut ws = KtWorkspace::default();
            ws.parse(src.as_bytes());
            if ws.syntax_errors > 0 {
                continue;
            }
            // Walk down the wrapper to the node whose children are the pattern.
            let mut holder = 0u32;
            let mut ok = true;
            for &k in path {
                match ws.tree.children(holder).find(|&c| ws.tree.k(c) == k) {
                    Some(c) => holder = c,
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                continue;
            }
            // The pattern's own nodes: the holder's children that hold any tokens (a file always
            // has an import list, empty unless the pattern is imports).
            let roots: Vec<u32> = ws.tree.children(holder).filter(|&c| ws.tree.tok_end[c as usize] > ws.tree.tok_start[c as usize]).collect();
            if roots.is_empty() {
                continue;
            }
            let root_kind = if roots.len() > 1 { K::Block } else { ws.tree.k(roots[0]) };
            let p = Pattern { src: src.into_bytes(), ws, roots, root_kind, text: pattern.trim().to_string() };
            if roots_len_one_hole(&p) {
                return Err(format!("pattern `{}` is only a hole; it would match everything", p.text));
            }
            return Ok(p);
        }
        Err(format!("pattern `{}` is not valid Kotlin (as statements, a member or a file)", pattern.trim()))
    }

    fn file(&self) -> KtFile<'_> {
        KtFile::new("<pattern>", &self.src, &self.ws.lexed, &self.ws.tree)
    }

    /// The names of the pattern's holes (not `_`).
    pub fn holes(&self) -> Vec<String> {
        let p = self.file();
        let mut out: Vec<String> = Vec::new();
        for t in 0..p.toks().len() as u32 {
            if let Some((name, _)) = hole(p.tok_text(t)) {
                if name != "_" && !out.iter().any(|n| n == name) {
                    out.push(name.to_string());
                }
            }
        }
        out
    }

    /// The identifiers the pattern requires (not holes): a file without them cannot match.
    pub fn required_words(&self) -> Vec<Vec<u8>> {
        let p = self.file();
        let mut out: Vec<Vec<u8>> = Vec::new();
        for &r in &self.roots {
            for t in p.tok_range(r) {
                let tok = p.tok(t);
                if tok.kind == T::Ident {
                    let text = tok.text(p.src);
                    if hole(text).is_none() && !out.iter().any(|w| w == text) {
                        out.push(text.to_vec());
                    }
                }
            }
        }
        out
    }

    /// Try the pattern at a node. On a match, the bindings and the nodes matched (one, or a run of
    /// statements).
    pub fn matches(&self, f: &KtFile, n: u32) -> Option<(Bindings, u32, u32)> {
        let p = self.file();
        let mut b = Bindings::default();
        if self.roots.len() == 1 {
            if f.tree.k(n) != self.root_kind {
                return None;
            }
            return Matcher { p: &p, f }.node(self.roots[0], n, &mut b).then_some((b, n, n));
        }
        // Several statements: any run of the block's statements, in order.
        if f.tree.k(n) != K::Block {
            return None;
        }
        let kids: Vec<u32> = f.tree.children(n).collect();
        let m = Matcher { p: &p, f };
        for start in 0..kids.len() {
            let mut b = Bindings::default();
            let mut end = None;
            if m.seq(&self.roots, &kids[start..], &mut b, false, &mut |used| {
                end = Some(used);
                true
            }) {
                let used = end.unwrap_or(0);
                if used > 0 {
                    return Some((b, kids[start], kids[start + used - 1]));
                }
            }
        }
        None
    }
}

fn roots_len_one_hole(p: &Pattern) -> bool {
    let f = p.file();
    p.roots.len() == 1 && hole(f.text(p.roots[0])).is_some()
}

struct Matcher<'a, 'p, 't> {
    p: &'a KtFile<'p>,
    f: &'a KtFile<'t>,
}

impl Matcher<'_, '_, '_> {
    /// Bind a name to a run of target nodes, or check it against an earlier binding.
    fn bind(&self, b: &mut Bindings, name: &str, first: u32, last: u32) -> bool {
        if name == "_" {
            return true;
        }
        if let Some((a, z)) = b.get(name) {
            return self.same_text(a, z, first, last);
        }
        b.vars.push((name.to_string(), first, last));
        true
    }

    /// Whether two runs of target nodes have the same tokens.
    fn same_text(&self, a: u32, z: u32, c: u32, d: u32) -> bool {
        let f = self.f;
        let range = |s: u32, e: u32| -> std::ops::Range<u32> {
            if s == u32::MAX {
                0..0
            } else {
                f.tok_range(s).start..f.tok_range(e).end
            }
        };
        let (r1, r2) = (range(a, z), range(c, d));
        r1.len() == r2.len() && r1.zip(r2).all(|(x, y)| f.tok(x).kind == f.tok(y).kind && f.tok_text(x) == f.tok_text(y))
    }

    /// The tokens of a node that are not inside its children, without separators.
    fn own_tokens(file: &KtFile, n: u32, out: &mut Vec<u32>) {
        out.clear();
        let mut t = file.tree.tok_start[n as usize];
        let end = file.tree.tok_end[n as usize];
        let mut kids = file.tree.children(n);
        let mut next_kid = kids.next();
        while t < end {
            if let Some(kid) = next_kid {
                if t >= file.tree.tok_start[kid as usize] {
                    let ke = file.tree.tok_end[kid as usize];
                    next_kid = kids.next();
                    if ke > t {
                        t = ke;
                    }
                    continue;
                }
            }
            let k = file.tok(t).kind;
            if k != T::Comma && k != T::Semi {
                out.push(t);
            }
            t += 1;
        }
    }

    fn node(&self, pn: u32, tn: u32, b: &mut Bindings) -> bool {
        let (p, f) = (self.p, self.f);
        if let Some((name, many)) = hole(p.text(pn)) {
            if !hole_accepts(p.tree.k(pn), f.tree.k(tn)) {
                return false;
            }
            // A hole that is a whole node; a `$$$` here (not among siblings) takes the one node.
            let _ = many;
            return self.bind(b, name, tn, tn);
        }
        let pk = p.tree.k(pn);
        if pk != f.tree.k(tn) {
            return false;
        }
        // Tokens of the node itself: exactly, or (lenient kinds) the pattern's in order among the
        // target's.
        let (mut pt, mut tt) = (Vec::new(), Vec::new());
        Self::own_tokens(p, pn, &mut pt);
        Self::own_tokens(f, tn, &mut tt);
        let same = |x: u32, y: u32| p.tok(x).kind == f.tok(y).kind && p.tok_text(x) == f.tok_text(y);
        if lenient(pk) {
            let mut j = 0;
            for &x in &pt {
                while j < tt.len() && !same(x, tt[j]) {
                    j += 1;
                }
                if j == tt.len() {
                    return false;
                }
                j += 1;
            }
        } else if pt.len() != tt.len() || !pt.iter().zip(&tt).all(|(&x, &y)| same(x, y)) {
            return false;
        }
        let pk_kids: Vec<u32> = p.tree.children(pn).collect();
        let tk_kids: Vec<u32> = f.tree.children(tn).collect();
        if pk == K::Call {
            if let Some(r) = self.call_any_args(&pk_kids, &tk_kids, b) {
                return r;
            }
        }
        self.seq(&pk_kids, &tk_kids, b, lenient(pk), &mut |used| used == tk_kids.len() || lenient(pk))
    }

    /// `f($$$X)` with no trailing lambda in the pattern: the hole takes the target's argument
    /// list and trailing lambdas, whatever they are. `None` when the pattern is not of that form.
    fn call_any_args(&self, pk: &[u32], tk: &[u32], b: &mut Bindings) -> Option<bool> {
        let p = self.p;
        let args = *pk.iter().find(|&&c| p.tree.k(c) == K::ValueArgumentList)?;
        if pk.iter().any(|&c| p.tree.k(c) == K::LambdaArgument) {
            return None;
        }
        let only: Vec<u32> = p.tree.children(args).collect();
        if only.len() != 1 {
            return None;
        }
        let (name, many) = hole(p.text(only[0]))?;
        if !many {
            return None;
        }
        // Everything before the argument list must match as usual (callee, type arguments).
        let head: Vec<u32> = pk.iter().copied().take_while(|&c| c != args).collect();
        let f = self.f;
        // Type arguments the pattern does not spell out may be anything (`runCatching<Int> { }`).
        let pattern_has_type_args = head.iter().any(|&c| p.tree.k(c) == K::TypeArgumentList);
        let t_head: Vec<u32> = tk
            .iter()
            .copied()
            .take_while(|&c| !matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument))
            .filter(|&c| pattern_has_type_args || f.tree.k(c) != K::TypeArgumentList)
            .collect();
        if head.len() != t_head.len() || !head.iter().zip(&t_head).all(|(&x, &y)| self.node(x, y, b)) {
            return Some(false);
        }
        let rest: Vec<u32> = tk.iter().copied().filter(|&c| matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument)).collect();
        let ok = match (rest.first(), rest.last()) {
            (Some(&a), Some(&z)) => self.bind(b, name, a, z),
            _ => self.bind(b, name, u32::MAX, u32::MAX),
        };
        Some(ok)
    }

    /// Match pattern siblings against target siblings. `lenient`: target siblings the pattern
    /// does not mention may be skipped. `done` is called with how many target siblings were used
    /// and says whether that is acceptable; the search backtracks otherwise.
    fn seq(&self, pk: &[u32], tk: &[u32], b: &mut Bindings, lenient: bool, done: &mut dyn FnMut(usize) -> bool) -> bool {
        self.seq_at(pk, 0, tk, 0, b, lenient, done)
    }

    #[allow(clippy::too_many_arguments)]
    fn seq_at(&self, pk: &[u32], i: usize, tk: &[u32], j: usize, b: &mut Bindings, lenient: bool, done: &mut dyn FnMut(usize) -> bool) -> bool {
        if i == pk.len() {
            return done(j);
        }
        let p = self.p;
        if let Some((name, true)) = hole(p.text(pk[i])) {
            // A run: try every length, shortest first.
            for end in j..=tk.len() {
                let saved = b.vars.len();
                let ok = if end == j { self.bind(b, name, u32::MAX, u32::MAX) } else { self.bind(b, name, tk[j], tk[end - 1]) };
                if ok && self.seq_at(pk, i + 1, tk, end, b, lenient, done) {
                    return true;
                }
                b.vars.truncate(saved);
            }
            return false;
        }
        let mut k = j;
        while k < tk.len() {
            let saved = b.vars.len();
            if self.node(pk[i], tk[k], b) && self.seq_at(pk, i + 1, tk, k + 1, b, lenient, done) {
                return true;
            }
            b.vars.truncate(saved);
            if !lenient {
                return false;
            }
            k += 1;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(pattern: &str, code: &str) -> usize {
        let p = Pattern::new(pattern).unwrap();
        let mut ws = KtWorkspace::default();
        ws.parse(code.as_bytes());
        let f = KtFile::new("t.kt", code.as_bytes(), &ws.lexed, &ws.tree);
        (0..ws.tree.len()).filter(|&n| p.matches(&f, n).is_some()).count()
    }

    fn bound(pattern: &str, code: &str, name: &str) -> Vec<String> {
        let p = Pattern::new(pattern).unwrap();
        let mut ws = KtWorkspace::default();
        ws.parse(code.as_bytes());
        let f = KtFile::new("t.kt", code.as_bytes(), &ws.lexed, &ws.tree);
        (0..ws.tree.len()).filter_map(|n| p.matches(&f, n)).map(|(b, _, _)| b.text(&f, name).unwrap_or("").to_string()).collect()
    }

    #[test]
    fn calls() {
        let code = "fun f() {\n  runCatching { a() }\n  runCatching(x)\n  runCatchingExceptions { }\n  r.mapCatching { }\n}";
        assert_eq!(count("runCatching($$$)", code), 2);
        assert_eq!(count("$R.mapCatching($$$)", code), 1);
        assert_eq!(bound("$R.mapCatching($$$)", code, "R"), vec!["r"]);
        assert_eq!(count("runCatching { $$$ }", code), 1);
        assert_eq!(count("runCatching($$$)", "fun f() { runCatching<Int> { 1 } }"), 1);
        assert_eq!(count("runCatching<Int>($$$)", "fun f() { runCatching<Long> { 1 } }"), 0);
    }

    #[test]
    fn expressions_and_repeated_names() {
        let code = "fun f() { if (a == null) b(); if (a == a) c(); if (x.y == x.y) d() }";
        assert_eq!(count("$X == null", code), 1);
        assert_eq!(count("$X == $X", code), 2);
        assert_eq!(bound("$X == $X", code, "X"), vec!["a", "x.y"]);
    }

    #[test]
    fn declarations_are_lenient() {
        let code = "@Composable\nprivate fun Screen(a: Int) { }\nfun helper(): Int = 1\n@Composable fun Other() = Unit\n";
        assert_eq!(count("fun $F($$$)", code), 3);
        assert_eq!(count("@Composable fun $F($$$)", code), 2);
        assert_eq!(count("@Composable fun $F($$$) { $$$ }", code), 1);
        assert_eq!(count("private fun $F($$$)", code), 1);
        assert_eq!(bound("@Composable fun $F($$$)", code, "F"), vec!["Screen", "Other"]);
    }

    #[test]
    fn statement_runs() {
        let code = "fun f() { val a = 1\n val b = 2\n use(a, b)\n}";
        assert_eq!(count("val $A = $_\nval $B = $_", code), 1);
        // `val b = 2` then `use(a, b)` is a run of two; `val a = 1` is not followed by `use`.
        assert_eq!(count("val $A = $_\nuse($$$)", code), 1);
        assert_eq!(count("val $A = 1\nuse($$$)", code), 0);
    }

    #[test]
    fn rejects() {
        assert!(Pattern::new("$X").is_err());
        assert!(Pattern::new("fun (").is_err());
    }

    #[test]
    fn declaration_name_holes_skip_modifiers_and_type_params() {
        let code = "\
@Composable
public suspend fun <T> myFun(a: Int) {}
@Deprecated(\"x\")
private class MyClass<T>
@JvmField
val myVal = 42
";
        assert_eq!(bound("fun $F($$$)", code, "F"), vec!["myFun"]);
        assert_eq!(bound("class $C", code, "C"), vec!["MyClass"]);
        assert_eq!(bound("val $V = $_", code, "V"), vec!["myVal"]);
    }
}

fn hole_accepts(pk: K, tk: K) -> bool {
    match pk {
        K::Name => tk == K::Name,
        K::TypeReference | K::UserType => {
            matches!(tk, K::TypeReference | K::UserType | K::NullableType | K::FunctionType)
        }
        K::NameRef => !matches!(tk, K::ModifierList | K::TypeParameterList | K::Name),
        _ => true,
    }
}
