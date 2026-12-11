//! `kotlin.text.Regex` over `src/regex.rs` (a port of `java.util.regex`): construction with
//! `RegexOption`s, `matches`, `containsMatchIn`, `find` / `findAll` / `matchEntire` (a
//! `MatchResult` has `value` and `range`; capture groups are refused: `groupValues`, `groups`,
//! `destructured`), `replace` with a literal replacement or a lambda, `replaceFirst`, `split`.
//!
//! The matcher works on UTF-8 and byte offsets; Kotlin on UTF-16 units. Text with a lone
//! surrogate stops the rule, and so does a search that would start between the two halves of a
//! surrogate pair (after an empty match before a supplementary character): never approximated.

use super::util::*;
use super::{ctor, eprop, ext, konst, mem, prop, stat, TEXT};
use crate::regex::{flags, Regex};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::spec::RefusalKind;
use crate::rulesrc::value::{HostValue, IntRange, KStr, Res, SeqSource, SeqVal, Value};
use std::any::Any;
use std::rc::Rc;

/// A compiled `Regex`.
pub struct RegexVal {
    pub re: Regex,
    pub pattern: KStr,
}

impl HostValue for RegexVal {
    fn class(&self) -> ClassRef {
        ClassRef::Builtin(B::Regex)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn to_kstring(&self) -> Option<KStr> {
        Some(self.pattern.clone())
    }
}

/// A `RegexOption` constant.
pub struct OptionVal {
    pub name: &'static str,
    pub flag: u32,
}

impl HostValue for OptionVal {
    fn class(&self) -> ClassRef {
        ClassRef::Builtin(B::RegexOption)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn host_eq(&self, other: &dyn HostValue) -> Option<bool> {
        Some(other.as_any().downcast_ref::<OptionVal>().is_some_and(|o| o.flag == self.flag))
    }

    fn host_hash(&self) -> Option<u64> {
        Some(self.flag as u64)
    }

    fn to_kstring(&self) -> Option<KStr> {
        Some(KStr::new(self.name))
    }
}

/// A `MatchResult` (no groups).
pub struct MatchVal {
    pub value: KStr,
    /// UTF-16 start and end (exclusive).
    pub start: i32,
    pub end: i32,
}

impl HostValue for MatchVal {
    fn class(&self) -> ClassRef {
        ClassRef::Builtin(B::MatchResult)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A regex value, borrowed from its host object.
#[derive(Clone)]
pub struct Re(Rc<dyn HostValue>);

impl Re {
    pub fn get(&self) -> &RegexVal {
        self.0.as_any().downcast_ref::<RegexVal>().expect("checked by as_regex")
    }
}

pub fn as_regex(v: &Value) -> Option<Re> {
    match v {
        Value::Host(o) if o.as_any().is::<RegexVal>() => Some(Re(o.clone())),
        _ => None,
    }
}

/// `Pattern.compile(pattern, flags)`.
pub fn compile(h: &dyn Host, pat: &KStr, fl: u32) -> Res<Re> {
    let Some(p) = pat.as_str() else { return Err(unsup(h, "a regex with a lone surrogate")) };
    match Regex::with_flags(p, fl) {
        Ok(re) => Ok(Re(Rc::new(RegexVal { re, pattern: pat.clone() }))),
        Err(e) if e.contains("not supported") || e.contains("unsupported") => Err(unsup(h, format!("regex: {e}"))),
        Err(e) => Err(exc(h, "PatternSyntaxException", e)),
    }
}

fn option_flags(h: &dyn Host, v: &Value) -> Res<u32> {
    match v {
        Value::Host(o) => match o.as_any().downcast_ref::<OptionVal>() {
            Some(x) => Ok(x.flag),
            None => Err(unsup(h, "Regex: unexpected option")),
        },
        Value::Set(s) => {
            let mut f = 0;
            for x in s.borrow().items.iter() {
                f |= option_flags(h, x)?;
            }
            Ok(f)
        }
        Value::List(s) => {
            let mut f = 0;
            for x in s.borrow().items.iter() {
                f |= option_flags(h, x)?;
            }
            Ok(f)
        }
        _ => Err(unsup(h, "Regex: unexpected option")),
    }
}

/// `Regex(pattern, options)` (Kotlin adds `UNICODE_CASE` to `IGNORE_CASE`).
pub fn new_regex(h: &mut dyn Host, pat: &KStr, opts: &[Value]) -> Res<Value> {
    let mut fl = 0;
    for o in opts {
        fl |= option_flags(h, o)?;
    }
    if fl & flags::CASE_INSENSITIVE != 0 {
        fl |= flags::UNICODE_CASE;
    }
    let re = compile(h, pat, fl)?;
    Ok(Value::Host(re.0))
}

fn regex_ctor(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let pat = kstr(h, need(h, &a, 0, "Regex")?, "Regex")?;
    let opts: Vec<Value> = a.get(1).cloned().into_iter().collect();
    new_regex(h, &pat, &opts)
}

// --- text and offsets --------------------------------------------------------------------------

/// The input as the matcher sees it, with UTF-16 <-> byte conversions.
struct Txt {
    s: String,
    ascii: bool,
}

impl Txt {
    fn of(h: &dyn Host, k: &KStr) -> Res<Txt> {
        match k.as_str() {
            Some(s) => Ok(Txt { ascii: s.is_ascii(), s: s.to_string() }),
            None => Err(unsup(h, "regex input with a lone surrogate")),
        }
    }

    fn u16_of(&self, byte: usize) -> usize {
        if self.ascii {
            byte
        } else {
            self.s[..byte].encode_utf16().count()
        }
    }

    fn byte_of(&self, u: usize) -> Option<usize> {
        if self.ascii {
            return (u <= self.s.len()).then_some(u);
        }
        let mut n = 0;
        for (b, c) in self.s.char_indices() {
            if n == u {
                return Some(b);
            }
            n += c.len_utf16();
            if n > u {
                return None;
            }
        }
        (n == u).then_some(self.s.len())
    }

    fn len16(&self) -> usize {
        self.u16_of(self.s.len())
    }
}

/// `Matcher.find()` after the previous match `prev` (byte offsets), as Java continues.
fn next_find(h: &dyn Host, re: &Regex, t: &Txt, prev: Option<(usize, usize)>) -> Res<Option<(usize, usize)>> {
    let from = match prev {
        None => 0,
        Some((s, e)) if s == e => {
            if e >= t.s.len() {
                return Ok(None);
            }
            let w = t.s[e..].chars().next().map_or(1, |c| c.len_utf8());
            if w == 4 {
                return Err(unsup(h, "an empty regex match before a supplementary character"));
            }
            e + w
        }
        Some((_, e)) => e,
    };
    Ok(re.find_at(&t.s, from))
}

fn match_value(t: &Txt, s: usize, e: usize) -> Value {
    Value::Host(Rc::new(MatchVal { value: KStr::new(&t.s[s..e]), start: t.u16_of(s) as i32, end: t.u16_of(e) as i32 }))
}

pub fn contains_match_in(h: &mut dyn Host, re: &Re, k: &KStr) -> Res<bool> {
    let t = Txt::of(h, k)?;
    Ok(re.get().re.contains_match(&t.s))
}

pub fn regex_matches(h: &mut dyn Host, re: &Re, k: &KStr) -> Res<bool> {
    let t = Txt::of(h, k)?;
    Ok(re.get().re.matches(&t.s))
}

pub fn regex_find(h: &mut dyn Host, re: &Re, k: &KStr, start: usize) -> Res<Value> {
    let t = Txt::of(h, k)?;
    let Some(b) = t.byte_of(start) else { return Err(unsup(h, "find: start inside a surrogate pair")) };
    Ok(match re.get().re.find_at(&t.s, b) {
        Some((s, e)) => match_value(&t, s, e),
        None => Value::Null,
    })
}

fn literal_replacement(h: &dyn Host, rep: &Value) -> Res<Vec<u16>> {
    let r = kstr(h, rep, "replace")?;
    let u = r.units().into_owned();
    if u.iter().any(|&c| c == 0x24 || c == 0x5C) {
        return Err(h.stop(crate::rulesrc::spec::Stop::unsupported("a regex replacement with `$` or `\\` (capture references)")));
    }
    Ok(u)
}

/// `String.replace(Regex, String)` / `Regex.replace(input, String | transform)`.
pub fn regex_replace_all(h: &mut dyn Host, re: &Re, k: &KStr, rep: &Value) -> Res<Value> {
    let t = Txt::of(h, k)?;
    if let Value::Fun(_) = rep {
        // Kotlin's own loop over `next()`.
        let Some((s0, e0)) = re.get().re.find_at(&t.s, 0) else { return Ok(Value::Str(k.clone())) };
        let len16 = t.len16();
        let mut out: Vec<u16> = Vec::new();
        let src = k.units().into_owned();
        let (mut s, mut e) = (s0, e0);
        let mut last_start = 0usize;
        loop {
            let (us, ue) = (t.u16_of(s), t.u16_of(e));
            out.extend_from_slice(&src[last_start..us]);
            let m = match_value(&t, s, e);
            let r = h.invoke(rep, &[m])?;
            out.extend_from_slice(&kstr(h, &r, "replace")?.units());
            last_start = ue;
            // MatchResult.next(): from end (+1 when empty)
            let nb = if e == s {
                if e >= t.s.len() {
                    break;
                }
                let w = t.s[e..].chars().next().map_or(1, |c| c.len_utf8());
                if w == 4 {
                    return Err(unsup(h, "an empty regex match before a supplementary character"));
                }
                e + w
            } else {
                e
            };
            if last_start >= len16 {
                break;
            }
            match re.get().re.find_at(&t.s, nb) {
                Some((ns, ne)) => {
                    s = ns;
                    e = ne;
                }
                None => break,
            }
        }
        if last_start < len16 {
            out.extend_from_slice(&src[last_start..]);
        }
        return Ok(Value::Str(KStr::from_units(&out)));
    }
    let rep = literal_replacement(h, rep)?;
    let src = k.units().into_owned();
    let mut out: Vec<u16> = Vec::new();
    let mut last16 = 0usize;
    let mut prev = None;
    while let Some((s, e)) = next_find(h, &re.get().re, &t, prev)? {
        h.tick(1)?;
        let (us, ue) = (t.u16_of(s), t.u16_of(e));
        out.extend_from_slice(&src[last16..us]);
        out.extend_from_slice(&rep);
        last16 = ue;
        prev = Some((s, e));
    }
    out.extend_from_slice(&src[last16..]);
    Ok(Value::Str(KStr::from_units(&out)))
}

pub fn regex_replace_first(h: &mut dyn Host, re: &Re, k: &KStr, rep: &Value) -> Res<Value> {
    let t = Txt::of(h, k)?;
    let rep = literal_replacement(h, rep)?;
    let Some((s, e)) = re.get().re.find_at(&t.s, 0) else { return Ok(Value::Str(k.clone())) };
    let src = k.units().into_owned();
    let mut out = src[..t.u16_of(s)].to_vec();
    out.extend_from_slice(&rep);
    out.extend_from_slice(&src[t.u16_of(e)..]);
    Ok(Value::Str(KStr::from_units(&out)))
}

/// `Regex.split(input, limit)`.
pub fn regex_split(h: &mut dyn Host, re: &Re, k: &KStr, limit: i32) -> Res<Value> {
    if limit < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Limit must be non-negative, but was {limit}")));
    }
    let t = Txt::of(h, k)?;
    let first = if limit == 1 { None } else { next_find(h, &re.get().re, &t, None)? };
    let Some(mut m) = first else { return Ok(Value::list(vec![Value::Str(k.clone())])) };
    let src = k.units().into_owned();
    let mut out: Vec<Value> = Vec::new();
    let mut last = 0usize;
    let last_split = limit - 1;
    loop {
        h.tick(1)?;
        out.push(Value::Str(KStr::from_units(&src[last..t.u16_of(m.0)])));
        last = t.u16_of(m.1);
        if last_split >= 0 && out.len() as i32 == last_split {
            break;
        }
        match next_find(h, &re.get().re, &t, Some(m))? {
            Some(n) => m = n,
            None => break,
        }
    }
    out.push(Value::Str(KStr::from_units(&src[last..])));
    Ok(Value::list(out))
}

// --- Regex members -----------------------------------------------------------------------------

fn the_re(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<Re> {
    match as_regex(this(h, a, what)?) {
        Some(r) => Ok(r),
        None => Err(unsup(h, format!("{what}: not a Regex"))),
    }
}

fn re_matches(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "matches")?;
    let k = kstr(h, need(h, &a, 0, "matches")?, "matches")?;
    Ok(Value::Bool(regex_matches(h, &re, &k)?))
}

fn re_contains_match_in(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "containsMatchIn")?;
    let k = kstr(h, need(h, &a, 0, "containsMatchIn")?, "containsMatchIn")?;
    Ok(Value::Bool(contains_match_in(h, &re, &k)?))
}

fn re_find(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "find")?;
    let k = kstr(h, need(h, &a, 0, "find")?, "find")?;
    let start = opt_int(h, &a, 1, 0, "find")?;
    if start < 0 || start as u32 > k.len() {
        return Err(exc(h, "IndexOutOfBoundsException", format!("Start index out of bounds: {start}")));
    }
    regex_find(h, &re, &k, start as usize)
}

fn re_find_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "findAll")?;
    let k = kstr(h, need(h, &a, 0, "findAll")?, "findAll")?;
    let start = opt_int(h, &a, 1, 0, "findAll")?;
    if start < 0 || start as u32 > k.len() {
        return Err(exc(h, "IndexOutOfBoundsException", format!("Start index out of bounds: {start}")));
    }
    let t = Txt::of(h, &k)?;
    let Some(b) = t.byte_of(start as usize) else { return Err(unsup(h, "findAll: start inside a surrogate pair")) };
    let mut out = Vec::new();
    let mut cur = re.get().re.find_at(&t.s, b);
    while let Some((s, e)) = cur {
        h.tick(1)?;
        out.push(match_value(&t, s, e));
        // MatchResult.next(): end (+1 when empty); stops past the end
        let nb = if e == s {
            if e >= t.s.len() {
                break;
            }
            let w = t.s[e..].chars().next().map_or(1, |c| c.len_utf8());
            if w == 4 {
                return Err(unsup(h, "an empty regex match before a supplementary character"));
            }
            e + w
        } else {
            e
        };
        cur = re.get().re.find_at(&t.s, nb);
    }
    Ok(Value::Seq(Rc::new(SeqVal { source: SeqSource::Values(out), ops: Vec::new() })))
}

fn re_match_entire(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "matchEntire")?;
    let k = kstr(h, need(h, &a, 0, "matchEntire")?, "matchEntire")?;
    let t = Txt::of(h, &k)?;
    Ok(if re.get().re.matches(&t.s) { match_value(&t, 0, t.s.len()) } else { Value::Null })
}

fn re_replace(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "replace")?;
    let k = kstr(h, need(h, &a, 0, "replace")?, "replace")?;
    let rep = need(h, &a, 1, "replace")?.clone();
    regex_replace_all(h, &re, &k, &rep)
}

fn re_replace_first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "replaceFirst")?;
    let k = kstr(h, need(h, &a, 0, "replaceFirst")?, "replaceFirst")?;
    let rep = need(h, &a, 1, "replaceFirst")?.clone();
    regex_replace_first(h, &re, &k, &rep)
}

fn re_split(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let re = the_re(h, &a, "split")?;
    let k = kstr(h, need(h, &a, 0, "split")?, "split")?;
    let limit = opt_int(h, &a, 1, 0, "split")?;
    regex_split(h, &re, &k, limit)
}

fn re_pattern(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Str(the_re(h, &a, "pattern")?.get().pattern.clone()))
}

fn escape(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = kstr(h, need(h, &a, 0, "escape")?, "escape")?;
    let Some(s) = k.as_str() else { return Err(unsup(h, "escape: lone surrogate")) };
    // Pattern.quote
    Ok(Value::str(&if s.contains("\\E") { format!("\\Q{}\\E", s.replace("\\E", "\\E\\\\E\\Q")) } else { format!("\\Q{s}\\E") }))
}

fn option_const(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (name, flag) = match a.data {
        0 => ("IGNORE_CASE", flags::CASE_INSENSITIVE),
        1 => ("MULTILINE", flags::MULTILINE),
        2 => ("DOT_MATCHES_ALL", flags::DOTALL),
        3 => ("LITERAL", flags::LITERAL),
        4 => ("COMMENTS", flags::COMMENTS),
        5 => ("UNIX_LINES", flags::UNIX_LINES),
        _ => return Err(unsup(h, "RegexOption")),
    };
    Ok(Value::Host(Rc::new(OptionVal { name, flag })))
}

// --- MatchResult ---------------------------------------------------------------------------------

fn the_match<'a>(h: &dyn Host, a: &'a Args<'_>, what: &str) -> Res<&'a MatchVal> {
    match this(h, a, what)? {
        Value::Host(o) => o.as_any().downcast_ref::<MatchVal>().ok_or_else(|| unsup(h, format!("{what}: not a MatchResult"))),
        _ => Err(unsup(h, format!("{what}: not a MatchResult"))),
    }
}

fn m_value(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Str(the_match(h, &a, "value")?.value.clone()))
}

fn m_range(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_match(h, &a, "range")?;
    Ok(Value::Range(IntRange { first: m.start, last: m.end - 1, step: 1 }))
}

fn never_run(h: &mut dyn Host, _a: Args<'_>) -> Res<Value> {
    Err(unsup(h, "capture groups"))
}

pub fn register(t: &mut Table) {
    let re = &[B::Regex];
    ctor(TEXT, "Regex", 1, 2, regex_ctor).d("Regex(pattern) or Regex(pattern, option | set of options); IGNORE_CASE adds UNICODE_CASE").add(t);
    mem(re, "matches", 1, 1, re_matches).d("whole input").add(t);
    mem(re, "containsMatchIn", 1, 1, re_contains_match_in).add(t);
    mem(re, "find", 1, 2, re_find).d("a MatchResult with value and range only").add(t);
    mem(re, "findAll", 1, 2, re_find_all).add(t);
    mem(re, "matchEntire", 1, 1, re_match_entire).add(t);
    mem(re, "replace", 2, 2, re_replace).inl().d("a literal replacement (no `$` or `\\`), or a lambda over MatchResult").add(t);
    mem(re, "replaceFirst", 2, 2, re_replace_first).add(t);
    mem(re, "split", 1, 2, re_split).add(t);
    prop(re, "pattern", re_pattern).add(t);
    stat(B::Regex, "escape", 1, 1, escape).d("Pattern.quote").add(t);
    for (i, n) in ["IGNORE_CASE", "MULTILINE", "DOT_MATCHES_ALL", "LITERAL", "COMMENTS", "UNIX_LINES"].into_iter().enumerate() {
        konst(B::RegexOption, n, option_const).data(i as u32).add(t);
    }
    let mr = &[B::MatchResult];
    prop(mr, "value", m_value).add(t);
    prop(mr, "range", m_range).add(t);
    for n in ["groupValues", "groups", "destructured"] {
        prop(mr, n, never_run).refused(RefusalKind::RegexCaptures).add(t);
    }
    let _ = (eprop, ext);
}
