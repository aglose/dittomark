//! detekt `PackageNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/PackageNaming.kt
//! Default options: {"aliases": ["PackageName"], "packagePattern": "[a-z]+(\.[a-z][A-Za-z0-9]*)*"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PackageNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["PackageName"],
};

const DEFAULT_PACKAGE_PATTERN: &str = "[a-z]+(\\.[a-z][A-Za-z0-9]*)*";

/// `[a-z]+(\.[a-z][A-Za-z0-9]*)*`, over the name's bytes: a first segment of lower-case letters
/// only, then segments that start with a lower-case letter and go on with letters and digits.
fn default_package(name: &[u8]) -> bool {
    let mut segments = name.split(|&c| c == b'.');
    let Some(first) = segments.next() else { return false };
    if first.is_empty() || !first.iter().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    segments.all(|s| match s {
        [head, rest @ ..] => head.is_ascii_lowercase() && rest.iter().all(|c| c.is_ascii_alphanumeric()),
        [] => false,
    })
}

/// A pattern option. detekt's default is matched by hand over the name's bytes, which allocates
/// nothing; any other pattern goes through the regex matcher.
struct Pattern {
    text: String,
    fast: Option<fn(&[u8]) -> bool>,
    regex: Option<Regex>,
}

impl Pattern {
    fn new(rule: &str, key: &str, text: String, default: &str, fast: fn(&[u8]) -> bool) -> Pattern {
        if text == default {
            return Pattern { text, fast: Some(fast), regex: None };
        }
        let regex = match Regex::new(&text) {
            Ok(r) => Some(r),
            Err(e) => {
                // detekt would either use the pattern or fail on it; lintel can do neither, so
                // it says so and reports nothing where this pattern would decide.
                eprintln!("lintel: {rule}: {key}: {e}; nothing is reported where this pattern would decide");
                None
            }
        };
        Pattern { text, fast: None, regex }
    }

    /// `name.matches(pattern)`: the whole name. True when the pattern could not be compiled.
    fn matches(&self, name: &[u8]) -> bool {
        if let Some(fast) = self.fast {
            return fast(name);
        }
        match &self.regex {
            Some(r) => std::str::from_utf8(name).map_or(false, |s| r.matches(s)),
            None => true,
        }
    }
}

pub struct Rule {
    package_pattern: Pattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { package_pattern: Pattern { text: String::new(), fast: None, regex: None } };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.package_pattern =
            Pattern::new(META.id, "packagePattern", cfg.str("packagePattern", DEFAULT_PACKAGE_PATTERN), DEFAULT_PACKAGE_PATTERN, default_package);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::PackageDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `KtPackageDirective.qualifiedName`: the names the compiler's parser kept for the
        // directive, joined with dots, each without its backticks.
        //
        // Which names those are is decided by `KotlinParsing.parsePackageName`, token by token,
        // and by which of its pieces `getPackageNames` can still reach. lintel's parser reads a
        // package name differently where the source is not a plain dotted name (it reads on
        // across line breaks, and stops at a keyword, a doubled or a leading dot), so the name is
        // worked out here from the tokens after `package`, the way the compiler does:
        //
        // - every name must be on the `package` line: at the first position that has a line break
        //   before it the name ends (`package⏎foo` is the empty name, `package foo.⏎Bar` is
        //   `foo`; a break before a dot is not looked at, so `package foo⏎.bar` is `foo.bar`);
        // - where a name is expected and something else stands (`package foo.in.Bar`), that
        //   token is skipped and the name goes on if a dot follows: `foo.Bar`;
        // - a dot where a name is expected (`package .Foo`, `package a. .b`) turns everything
        //   before it into an error element, and the name starts again after it.
        // (The directive may start with modifiers: `public package a`.)
        let Some(package) = f.own_token(n, T::Package) else { return };
        // The compiler's IDENTIFIER. lintel's lexer also makes an identifier of `$name`, which
        // is a FIELD_IDENTIFIER to the compiler.
        let is_name = |t: u32| {
            let tok = f.tok(t);
            tok.kind == T::Ident && f.src[tok.start as usize] != b'$'
        };
        let mut t = package + 1;
        // The tokens of the expression the directive ends up with: `chain..t`.
        let mut chain = t;
        let mut simple = true; // no dot after a name yet
        let mut fresh = false; // the chain was just started again after an error
        let mut broken = false;
        loop {
            let tok = f.tok(t);
            if tok.kind == T::Eof || tok.nl_before() {
                break;
            }
            if tok.kind == T::Dot {
                t += 1;
                chain = t;
                fresh = true;
                broken = false;
                continue;
            }
            if tok.kind == T::Unknown && t > package + 1 && f.tok(t - 1).kind == T::Dot && f.tok(t - 1).end == tok.start && &f.src[tok.start as usize..tok.end as usize] == b"`" {
                // A stray backtick right after a dot is passed over (see the parser's
                // `package_name`).
                t += 1;
                continue;
            }
            let found = is_name(t);
            // `expect(IDENTIFIER, …, recovery)`: anything else is skipped, unless it is one of
            // the tokens the parser recovers at.
            if found || !matches!(tok.kind, T::LBrace | T::RBrace | T::Semi) {
                t += 1;
            }
            if !simple && fresh {
                // After a name and a dot, a chain that starts again is wrapped in a
                // DOT_QUALIFIED_EXPRESSION that has no dot. `getPackageNames` asks it for its
                // receiver, which throws: detekt fails on such a file (`package a. .b`), so there
                // is nothing of detekt's to reproduce.
                broken = true;
            }
            fresh = false;
            if f.tok(t).kind != T::Dot {
                break;
            }
            t += 1;
            if simple && !found {
                chain = t;
            } else {
                simple = false;
            }
        }
        if broken {
            return;
        }

        let mut first = None; // first and last name tokens
        let mut last = 0;
        let mut verbatim = true; // the name is one unbroken piece of the source
        for i in chain..t {
            if !is_name(i) {
                continue;
            }
            let tok = f.tok(i);
            if first.is_none() {
                first = Some(i);
            } else {
                let prev_end = f.tok(last).end;
                if tok.start != prev_end + 1 || f.src[prev_end as usize] != b'.' {
                    verbatim = false;
                }
            }
            if f.src[tok.start as usize] == b'`' {
                verbatim = false;
            }
            last = i;
        }
        // No name: the empty package, which is never reported.
        let Some(first) = first else { return };
        let matches = if verbatim {
            self.package_pattern.matches(&f.src[f.tok(first).start as usize..f.tok(last).end as usize])
        } else {
            let mut name: Vec<u8> = Vec::new();
            for i in chain..t {
                if is_name(i) {
                    if !name.is_empty() {
                        name.push(b'.');
                    }
                    let text = f.tok_text(i);
                    name.extend_from_slice(if text.len() >= 2 && text[0] == b'`' { &text[1..text.len() - 1] } else { text });
                }
            }
            self.package_pattern.matches(&name)
        };
        if !matches {
            out.node(f, n, format!("Package name should match the pattern: {}", self.package_pattern.text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kotlin::KtWorkspace;

    /// The (line, column) of everything the rule reports in a file of this name.
    fn run(rule: &Rule, path: &str, src: &str) -> Vec<(u32, u32)> {
        let mut ws = KtWorkspace::default();
        if path.ends_with(".kts") { ws.parse_script(src.as_bytes()) } else { ws.parse(src.as_bytes()) }
        let f = KtFile::new(path, src.as_bytes(), &ws.lexed, &ws.tree);
        let mut out = Sink::new();
        rule.file(&f, &mut out);
        for n in 0..ws.tree.len() {
            if rule.kinds().contains(&ws.tree.k(n)) {
                rule.node(&f, n, &mut out);
            }
        }
        out.raw.iter().map(|r| ws.lexed.line_col(src.as_bytes(), r.off)).collect()
    }

    // The engine does not run detekt rules on scripts yet, so `lintel parity` cannot show this:
    // what detekt reports on the script fixture (its expected.xml).
    #[test]
    fn in_a_script() {
        let src = include_str!("../../../tests/fixtures/detekt/PackageNaming-script/Script.kts");
        assert_eq!(run(&Rule::default(), "Script.kts", src), [(1, 1)]);
        let src = include_str!("../../../tests/fixtures/detekt/PackageNaming-script/ScriptValid.kts");
        assert_eq!(run(&Rule::default(), "ScriptValid.kts", src), []);
    }
}
