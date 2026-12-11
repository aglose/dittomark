//! `greenlight dump --psi-members FILE` (`--api 1` for detekt 1.23.8's compiler). **Frozen
//! interface (E0); owner: P-psi.**
//!
//! Prints the `members-v1` format of `tools/rulesrc/MembersDump.kt`, byte for byte, so that
//! `tests/rulesrc_psi.rs` compares it with `tests/rulesrc/members/*.members` (written by
//! `tools/rulesrc/members-dump.sh --corpus` from `tests/parser/*.kt` with detekt 2.0.0-alpha.7):
//!
//! ```text
//! # members-v1 file=NAME utf16_len=N nodes=N errors=false
//! #ID Class start..end parent=#P children=[#C,...] hash=FNV64 text="first 80 chars..."
//!   member=value          (sorted by member; only rows with `PsiMember::dump`)
//! ```
//!
//! Only `KtElement`s are numbered (pre-order); offsets are UTF-16. A member whose row is not
//! registered is simply absent from greenlight's output: the test compares the lines greenlight
//! prints with the golden's lines of the same member, and counts the rest as not yet covered.
//!
//! `walk` prints the `walk-v1` format of `tools/rulesrc/PsiWalk.kt` (every element with its type,
//! class and range, then the visitor calls of a rule overriding every visitor method).

use super::classes::{self, PsiClass};
use super::members::{self, MemberValue};
use super::visit::{self, VisitMethod, VisitorHost};
use super::{FileCx, PsiId, PsiView};
use crate::kotlin::KtFile;
use crate::rulesrc::spec::ApiGen;
use crate::rulesrc::value::Res;
use std::collections::BTreeMap;
use std::fmt::Write;

fn file_name<'a>(f: &KtFile<'a>) -> &'a str {
    f.path.rsplit(['/', '\\']).next().unwrap_or(f.path)
}

/// The dump of one file. A file the view does not model (syntax errors) is an error.
pub fn psi_members(f: &KtFile, gen: ApiGen) -> Result<String, String> {
    let view = PsiView::build(f, gen);
    if view.has_errors() {
        return Err(format!("dump --psi-members: {}: the file has syntax errors (source rules skip it)", f.path));
    }
    let cx = FileCx { f, view: &view };
    Ok(members_dump(&cx))
}

/// The `members-v1` dump of a built view.
pub fn members_dump(cx: &FileCx<'_>) -> String {
    let view = cx.view;
    let gen = view.gen.unwrap_or(ApiGen::V2);
    let kt_element = classes::by_name("KtElement").expect("KtElement");
    // The KtElements, numbered in pre-order (= PsiId order).
    let mut num = vec![u32::MAX; view.len() as usize];
    let mut nodes = Vec::new();
    for n in 0..view.len() {
        if classes::is_subclass(gen, view.class(n), kt_element) {
            num[n as usize] = nodes.len() as u32;
            nodes.push(n);
        }
    }
    let r = Refs { view, num: &num };
    let (_, len) = view.text_range(view.root());
    let mut out = String::new();
    let _ = writeln!(out, "# members-v1 file={} utf16_len={} nodes={} errors=false", file_name(cx.f), len, nodes.len());
    for (id, &n) in nodes.iter().enumerate() {
        let (s, e) = view.text_range(n);
        let parent = if n == view.root() { "-1".to_string() } else { r.r(view.parent(n)) };
        let kids: Vec<String> = view.children(n).into_iter().filter(|&c| num[c as usize] != u32::MAX).map(|c| r.r(Some(c))).collect();
        let text = String::from_utf8_lossy(view.text(cx.f, n));
        let _ = writeln!(
            out,
            "#{id} {} {s}..{e} parent={parent} children=[{}] hash={:016x} text={}",
            view.class(n).name(),
            kids.join(","),
            text_hash(text.as_bytes()),
            quote(&text, 80)
        );
        let mut m = BTreeMap::new();
        members::dump_lines(cx, n, &|v| r.fmt(cx, v), &mut m);
        for (k, v) in m {
            if let Some(v) = v {
                let _ = writeln!(out, "  {k}={v}");
            }
        }
    }
    out
}

/// How a dump prints element references.
struct Refs<'a> {
    view: &'a PsiView,
    num: &'a [u32],
}

impl Refs<'_> {
    fn r(&self, n: Option<PsiId>) -> String {
        match n {
            None => "null".to_string(),
            Some(n) if self.num[n as usize] != u32::MAX => format!("#{}", self.num[n as usize]),
            Some(n) => format!("?{}", self.view.class(n).name()),
        }
    }

    fn fmt(&self, cx: &FileCx<'_>, v: &Printed) -> String {
        match v {
            Printed::Ref(n) => self.r(*n),
            Printed::Refs(ns) => format!("[{}]", ns.iter().map(|&n| self.r(Some(n))).collect::<Vec<_>>().join(",")),
            Printed::Quote(s) => quote(s, 200),
            Printed::NullableQuote(s) => s.as_deref().map_or("null".to_string(), |s| quote(s, 200)),
            Printed::Raw(s) => s.clone(),
            Printed::Leaf(n) => match n {
                None => "null".to_string(),
                Some(n) => {
                    let (s, e) = cx.view.text_range(*n);
                    format!("leaf({s}..{e},{})", quote(&String::from_utf8_lossy(cx.view.text(cx.f, *n)), 80))
                }
            },
        }
    }
}

/// A member value as the dump prints it.
pub enum Printed {
    Ref(Option<PsiId>),
    Refs(Vec<PsiId>),
    /// `quote(s, 200)`.
    Quote(String),
    /// `null` or `quote(s, 200)`.
    NullableQuote(Option<String>),
    /// As is (`true`, `12`, `EQ`, `[private,public]`).
    Raw(String),
    /// `leaf(start..end,"text")`.
    Leaf(Option<PsiId>),
}

impl Printed {
    /// The usual printing of a member value: references as `#id`, strings quoted.
    pub fn of(v: MemberValue, cx: &FileCx<'_>) -> Printed {
        match v {
            MemberValue::Null => Printed::Ref(None),
            MemberValue::Bool(b) => Printed::Raw(b.to_string()),
            MemberValue::Int(i) => Printed::Raw(i.to_string()),
            MemberValue::Slice(s, e) => Printed::Quote(String::from_utf8_lossy(&cx.f.src[s as usize..e as usize]).into_owned()),
            MemberValue::Str(s) | MemberValue::FqName(s) | MemberValue::Name(s) => Printed::Quote(s),
            MemberValue::Node(n) => Printed::Ref(Some(n)),
            MemberValue::Nodes(ns) => Printed::Refs(ns),
            MemberValue::Strs(ss) => Printed::Raw(format!("[{}]", ss.iter().map(|s| quote(s, 200)).collect::<Vec<_>>().join(","))),
            MemberValue::ElementType(t) => Printed::Raw(t.debug().to_string()),
            MemberValue::Range(s, e) => Printed::Raw(format!("({s},{e})")),
            MemberValue::ImportPath { fq, all_under, alias } => {
                let p = if all_under { format!("{fq}.*") } else { fq };
                Printed::Quote(match alias {
                    Some(a) => format!("{p} as {a}"),
                    None => p,
                })
            }
        }
    }
}

/// FNV-1a 64 of the element's text as UTF-8, as `MembersDump.kt` hashes it.
pub fn text_hash(text: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in text {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// `MembersDump.quote`: at most `max` UTF-16 units, escaped, `...` when cut.
pub fn quote(s: &str, max: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let mut out = String::from("\"");
    let limit = units.len().min(max);
    for c in char::decode_utf16(units[..limit].iter().copied()) {
        match c {
            Ok('\\') => out.push_str("\\\\"),
            Ok('"') => out.push_str("\\\""),
            Ok('\n') => out.push_str("\\n"),
            Ok('\r') => out.push_str("\\r"),
            Ok('\t') => out.push_str("\\t"),
            Ok(c) if (c as u32) < 0x20 || c as u32 == 0x7f => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            Ok(c) => out.push(c),
            // Half a surrogate pair, cut at the limit: Java appends the lone unit, which UTF-8
            // encoding turns into `?`.
            Err(_) => out.push('?'),
        }
    }
    if units.len() > max {
        out.push_str("...");
    }
    out.push('"');
    out
}

/// The `walk-v1` dump of one file (`tools/rulesrc/PsiWalk.kt`).
pub fn walk(f: &KtFile, gen: ApiGen) -> Result<String, String> {
    let view = PsiView::build(f, gen);
    if view.has_errors() {
        return Err(format!("{}: the file has syntax errors (source rules skip it)", f.path));
    }
    let mut out = String::new();
    let (_, len) = view.text_range(view.root());
    let _ = writeln!(out, "# walk-v1 file={} utf16_len={} elements={} errors=false", file_name(f), len, view.len());
    let mut depth = vec![0u32; view.len() as usize];
    for n in 0..view.len() {
        let d = view.parent(n).map_or(0, |p| depth[p as usize] + 1);
        depth[n as usize] = d;
        let (s, e) = view.text_range(n);
        let _ = writeln!(out, "#{n} {d} {} {} {s}..{e}", view.element_type(n).debug(), view.class(n).name());
    }
    let mut host = LogAll { view: &view, gen, out: String::new() };
    let _ = visit::accept(&view, gen, view.root(), &mut host);
    out.push_str(&host.out);
    Ok(out)
}

/// A visitor that overrides every method with `log; super.visitX(e)`.
struct LogAll<'a> {
    view: &'a PsiView,
    gen: ApiGen,
    out: String,
}

impl VisitorHost for LogAll<'_> {
    fn call_override(&mut self, m: VisitMethod, node: PsiId) -> Res<bool> {
        let _ = writeln!(self.out, "visit {} #{node}", visit::info(self.gen, m).name);
        let (view, gen) = (self.view, self.gen);
        visit::default_visit(view, gen, m, node, self)?;
        Ok(true)
    }

    fn tick(&mut self) -> Res<()> {
        Ok(())
    }
}

/// Whether every class the view gives an element exists in its generation (a sanity check
/// the tests run on every file).
pub fn classes_exist(view: &PsiView) -> bool {
    let gen = view.gen.unwrap_or(ApiGen::V2);
    (0..view.len()).all(|n| view.class(n) == PsiClass::PSI_ELEMENT || view.class(n).exists_in(gen))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_of_empty_text_is_the_fnv_basis() {
        // `#1 KtPackageDirective 0..0 ... hash=cbf29ce484222325 text=""` in every golden.
        assert_eq!(format!("{:016x}", text_hash(b"")), "cbf29ce484222325");
    }

    #[test]
    fn quoting_escapes_and_cuts_in_utf16_units() {
        assert_eq!(quote("a\"b\\c\nd\te\u{1}", 200), "\"a\\\"b\\\\c\\nd\\te\\u0001\"");
        assert_eq!(quote("abcdef", 3), "\"abc...\"");
        assert_eq!(quote("\u{1F600}x", 2), "\"\u{1F600}...\"");
    }
}
