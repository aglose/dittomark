//! detekt `ImplicitDefaultLocale` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/ImplicitDefaultLocale.kt
//! Default options: {}
//!
//! A rule of the second pass. `x.format(…)` is reported when the call resolves to one of the
//! standard library's `kotlin.text.format` functions whose first parameter is not a
//! `java.util.Locale`, unless the format string is a constant with only conversions the locale
//! cannot affect. Resolution is needed twice: that `format` is the standard library's (the
//! receiver is a `String`, or `String` itself, and nothing nearer is called `format`), and which
//! overload it is (whether the first argument is a `Locale`). Where either is unknown the rule
//! says nothing.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ImplicitDefaultLocale",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const LOCALE: &str = "java.util.Locale";

/// A string template without interpolation: its entries' text, as written.
fn constant_string<'a>(f: &KtFile<'a>, e: u32) -> Option<Vec<u8>> {
    if f.tree.k(e) != K::StringTemplate {
        return None;
    }
    let mut out = Vec::new();
    for c in f.tree.children(e) {
        match f.tree.k(c) {
            K::LiteralStringEntry | K::EscapeStringEntry => out.extend_from_slice(f.text(c)),
            _ => return None,
        }
    }
    Some(out)
}

/// Whether every conversion of a `java.util.Formatter` format string is one the default locale
/// cannot affect. detekt's regex, by hand:
/// `%(?:\d+\$)?[-#+ 0,(]*\d*(?:\.\d+)?([tT][a-zA-Z]|[a-zA-Z%])`.
fn only_locale_independent(s: &[u8]) -> bool {
    const INDEPENDENT: &[&[u8]] = &[b"x", b"X", b"o", b"a", b"A", b"b", b"B", b"h", b"H", b"s", b"c", b"n", b"%"];
    let digits = |mut i: usize| {
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'%' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        // An argument index: digits and `$`.
        let d = digits(j);
        if d > j && s.get(d) == Some(&b'$') {
            j = d + 1;
        }
        while j < s.len() && b"-#+ 0,(".contains(&s[j]) {
            j += 1;
        }
        j = digits(j);
        if s.get(j) == Some(&b'.') {
            let d = digits(j + 1);
            if d > j + 1 {
                j = d;
            }
        }
        let conv: Option<&[u8]> = match s.get(j) {
            Some(b't' | b'T') if s.get(j + 1).is_some_and(|c| c.is_ascii_alphabetic()) => Some(&s[j..j + 2]),
            Some(c) if c.is_ascii_alphabetic() || *c == b'%' => Some(&s[j..j + 1]),
            _ => None,
        };
        match conv {
            Some(c) => {
                if !INDEPENDENT.contains(&c) {
                    return false;
                }
                i = j + c.len();
            }
            // No conversion here: the regex finds nothing at this `%`.
            None => i += 1,
        }
    }
    true
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified, K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Sem, e: u32, out: &mut Sink) {
        let f = cx.f;
        let mut kids = f.tree.children(e);
        let (Some(recv), Some(sel)) = (kids.next(), kids.next()) else { return };
        if f.tree.k(sel) != K::Call {
            return;
        }
        let Some(callee) = f.tree.first_child(sel) else { return };
        if f.text(callee) != b"format" || f.tree.k(callee) != K::NameRef {
            return;
        }
        let Ok(cands) = cx.call_cands(sel) else { return };
        // Every function the call can mean must be `kotlin.text.format`.
        let is_std = |c: &crate::sem::infer::Cand| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin.text" && c.sig.decl.is_none();
        if !cands.iter().all(is_std) {
            return;
        }
        let takes_locale = |c: &crate::sem::infer::Cand| c.sig.params.first().is_some_and(|p| ty::is_class(&p.ty, LOCALE));
        let with = cands.iter().filter(|c| takes_locale(c)).count();
        if with == cands.len() {
            return;
        }
        if with > 0 {
            // Both kinds fit the argument count: the first argument's type decides.
            let first = value_args(f, sel).next();
            let Some(first) = first else { return };
            if let Some(n) = f.tree.child(first, K::ValueArgumentName) {
                if f.text(n) == b"locale" {
                    return;
                }
                // Another parameter by name first: which overload is not worked out.
                return;
            }
            if f.own_token(first, T::Mul).is_none() {
                let Some(arg) = arg_expression(f, first) else { return };
                match cx.type_of(arg) {
                    Ty::Class { fq, .. } if &*fq == LOCALE => return,
                    Ty::Class { .. } => {}
                    // `null`, a type parameter, or unknown.
                    _ => return,
                }
                if f.tree.k(deparenthesize(f, arg)) == K::Null {
                    return;
                }
            }
        }
        // A constant format string whose conversions do not depend on the locale.
        let format_string = constant_string(f, recv).or_else(|| {
            // `call.valueArguments.firstOrNull()`: a trailing lambda is an argument too.
            let first = f.tree.children(sel).find(|&c| matches!(f.tree.k(c), K::ValueArgumentList | K::LambdaArgument))?;
            let arg = if f.tree.k(first) == K::ValueArgumentList { f.tree.children(first).find(|&c| f.tree.k(c) == K::ValueArgument).or_else(|| f.tree.child(sel, K::LambdaArgument))? } else { first };
            if f.tree.k(arg) != K::ValueArgument {
                return None;
            }
            constant_string(f, arg_expression(f, arg)?)
        });
        if let Some(s) = format_string {
            if only_locale_independent(&s) {
                return;
            }
        }
        out.node(f, e, format!("{} uses implicitly default locale for string formatting.", f.text_str(e)));
    }
}

#[cfg(test)]
mod tests {
    use super::only_locale_independent;

    #[test]
    fn conversions() {
        assert!(only_locale_independent(b"%x %X %s %% %n"));
        assert!(only_locale_independent(b"no conversions"));
        assert!(!only_locale_independent(b"%d"));
        assert!(!only_locale_independent(b"%1$05.2f"));
        assert!(!only_locale_independent(b"%tY"));
        assert!(!only_locale_independent(b"%S"));
        assert!(only_locale_independent(b"%5.x"));
        assert!(only_locale_independent(b"100%"));
        assert!(only_locale_independent(b"%08x"));
    }
}
