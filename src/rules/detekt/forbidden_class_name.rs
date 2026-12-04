//! detekt `ForbiddenClassName` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/ForbiddenClassName.kt
//! Default options: {"forbiddenName": []}

use super::class_naming::CLASS_OR_OBJECT;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenClassName",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// One `forbiddenName` entry: detekt's `pathGlobToRegex` of it, which the message quotes, and a
/// matcher for it.
struct Forbidden {
    /// `glob.replace(".", "\\.").replace("*", ".*").replace("?", ".")`
    regex_text: String,
    matcher: Matcher,
}

enum Matcher {
    /// The entry holds nothing a regex gives meaning to other than `.`, `*` and `?`, so the regex
    /// detekt builds is the glob: `*` any run of characters, `?` any one, the rest themselves.
    Glob(Vec<u8>),
    /// Anything else is whatever Java makes of the converted text (`Foo|Bar`, `[A-Z]*`, …).
    Regex(Regex),
    Unsupported,
}

/// The whole of `name` against a glob of `*`, `?` and literal bytes. `?` is one character, as
/// the regex `.` is, so it takes a whole UTF-8 sequence.
///
/// Quirk: `?` and `*` are Java's `.` and `.*`, and `.` does not match a line terminator. A name in
/// backticks can hold one (U+0085, U+2028, U+2029), and then no wildcard matches it.
fn glob_matches(glob: &[u8], name: &[u8]) -> bool {
    // `\n`, `\r`, U+0085, U+2028 or U+2029 at `i`.
    let line_terminator = |i: usize| match name[i] {
        b'\n' | b'\r' => true,
        0xC2 => name.get(i + 1) == Some(&0x85),
        0xE2 => name.get(i + 1) == Some(&0x80) && matches!(name.get(i + 2), Some(&0xA8) | Some(&0xA9)),
        _ => false,
    };
    let char_len = |b: u8| match b {
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xFF => 4,
        _ => 1,
    };
    let (mut g, mut n) = (0, 0);
    // Where to resume when a match fails after a `*`: the glob after the star, and the name
    // position the star is next made to swallow up to.
    let mut star: Option<(usize, usize)> = None;
    loop {
        if g < glob.len() && glob[g] == b'*' {
            star = Some((g + 1, n));
            g += 1;
            continue;
        }
        if n < name.len() && g < glob.len() {
            if glob[g] == b'?' {
                if !line_terminator(n) {
                    g += 1;
                    n = (n + char_len(name[n])).min(name.len());
                    continue;
                }
            } else if glob[g] == name[n] {
                g += 1;
                n += 1;
                continue;
            }
        } else if n == name.len() && g == glob.len() {
            return true;
        }
        match star {
            Some((sg, sn)) if sn < name.len() && !line_terminator(sn) => {
                let next = (sn + char_len(name[sn])).min(name.len());
                star = Some((sg, next));
                g = sg;
                n = next;
            }
            _ => return false,
        }
    }
}

pub struct Rule {
    forbidden: Vec<Forbidden>,
    /// An entry that does not compile (an invalid option): report nothing.
    unsupported: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { forbidden: Vec::new(), unsupported: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.forbidden = cfg
            .list("forbiddenName", &[])
            .iter()
            .map(|glob| {
                let regex_text = glob.replace('.', "\\.").replace('*', ".*").replace('?', ".");
                let plain = glob.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'*' | b'?') || b >= 128);
                let matcher = if plain {
                    Matcher::Glob(glob.as_bytes().to_vec())
                } else {
                    match Regex::new(&regex_text) {
                        Ok(re) => Matcher::Regex(re),
                        Err(e) => {
                            // detekt fails the run on a pattern that does not compile.
                            cfg.invalid("forbiddenName", e);
                            Matcher::Unsupported
                        }
                    }
                };
                Forbidden { regex_text, matcher }
            })
            .collect();
        self.unsupported = self.forbidden.iter().any(|p| matches!(p.matcher, Matcher::Unsupported));
    }

    fn kinds(&self) -> &'static [K] {
        if self.forbidden.is_empty() || self.unsupported {
            &[]
        } else {
            &[K::Class, K::ObjectDeclaration]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `classOrObject.name ?: return`. The compiler names a companion object without a name
        // `Companion`, but only inside a class, where this rule never looks (see below); an
        // object literal and a top-level `companion object {}` have no name.
        let Some(name) = f.name(n) else { return };
        let hit = |p: &Forbidden| match &p.matcher {
            Matcher::Glob(glob) => glob_matches(glob, name),
            Matcher::Regex(re) => std::str::from_utf8(name).map_or(false, |s| re.matches(s)),
            Matcher::Unsupported => false,
        };
        if !self.forbidden.iter().any(hit) {
            return;
        }
        // Quirk: the rule overrides `visitClassOrObject` without calling super, so the visitor
        // never descends into a class or object: nothing declared inside one is checked.
        if f.tree.ancestor(n, CLASS_OR_OBJECT).is_some() {
            return;
        }
        let mut msg = format!("Class name {} is forbidden as it matches: ", String::from_utf8_lossy(name));
        let mut first = true;
        for p in self.forbidden.iter().filter(|p| hit(p)) {
            if !first {
                msg.push_str(", ");
            }
            first = false;
            msg.push_str(&p.regex_text);
        }
        out.name(f, n, msg);
    }
}
