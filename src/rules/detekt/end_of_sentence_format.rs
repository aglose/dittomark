//! detekt `EndOfSentenceFormat` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/EndOfSentenceFormat.kt
//! Default options: {"endOfSentenceFormat": "([.?!][ \t\n\r\f<])|([.?!:]$)"}

use crate::kotlin::kdoc;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EndOfSentenceFormat",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// Every kind of node that is a `KtDeclaration` the visitor reaches through `visitDeclaration`.
pub(super) const DECLARATIONS: &[K] = &[
    K::Class,
    K::ObjectDeclaration,
    K::EnumEntry,
    K::Fun,
    K::Property,
    K::TypeAlias,
    K::PrimaryConstructor,
    K::SecondaryConstructor,
    K::ClassInitializer,
    K::PropertyAccessor,
    K::ValueParameter,
    K::TypeParameter,
    K::DestructuringDeclaration,
    K::DestructuringEntry,
];

const DEFAULT_FORMAT: &str = "([.?!][ \\t\\n\\r\\f<])|([.?!:]$)";

/// The `endOfSentenceFormat` option.
enum Format {
    /// detekt's default pattern, matched by hand (`default_format_matches`).
    Default,
    Pattern(Regex),
    /// A pattern greenlight's matcher cannot compile: the rule then reports nothing rather than
    /// guess.
    Unsupported,
}

pub struct Rule {
    end_of_sentence_format: Format,
}

/// `Regex("([.?!][ \t\n\r\f<])|([.?!:]$)").containsMatchIn(text)`, without a regex: a `.`,
/// `?` or `!` followed by white space or `<`, or a text ending in `.`, `?`, `!` or `:`. Java's `$`
/// (no MULTILINE) also matches before a line terminator that ends the input.
fn default_format_matches(text: &str) -> bool {
    let b = text.as_bytes();
    if b.windows(2).any(|w| matches!(w[0], b'.' | b'?' | b'!') && matches!(w[1], b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'<')) {
        return true;
    }
    let ends = |t: &str| matches!(t.as_bytes().last(), Some(b'.' | b'?' | b'!' | b':'));
    let before_terminator = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix(|c| matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')));
    ends(text) || before_terminator.map_or(false, ends)
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { end_of_sentence_format: Format::Unsupported };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `startsWith("<") && contains(Regex("^<.+>"))`: a `>` later on the first line.
fn starts_with_html_tag(text: &str) -> bool {
    if !text.starts_with('<') {
        return false;
    }
    // `.` stops at a line terminator.
    let line_end = text.find(|c| matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')).unwrap_or(text.len());
    text[1..line_end].char_indices().any(|(i, c)| c == '>' && i > 0)
}

// --- detekt's `String.lastArgumentMatchesUrl()`: `URL(lastWord).toURI()` does not throw -------

/// The protocols `java.net.URL` has a handler for in a plain JDK.
const PROTOCOLS: &[&str] = &["http", "https", "ftp", "file", "jar", "mailto", "jrt", "jmod"];

fn is_ipv6_literal(s: &str) -> bool {
    // Hex groups separated by colons, at most one `::`, optionally ending in a dotted quad; a
    // `%scope` may follow.
    let s = s.split('%').next().unwrap_or(s);
    let (head, tail, compressed) = match s.find("::") {
        Some(i) => {
            if s[i + 2..].contains("::") {
                return false;
            }
            (&s[..i], &s[i + 2..], true)
        }
        None => (s, "", false),
    };
    let mut groups = 0;
    for (part, is_tail) in [(head, false), (tail, true)] {
        if part.is_empty() {
            continue;
        }
        let count = part.split(':').count();
        for (i, p) in part.split(':').enumerate() {
            let last = i == count - 1 && (is_tail || !compressed);
            if last && p.contains('.') {
                if p.split('.').count() != 4 || !p.split('.').all(|q| !q.is_empty() && q.len() <= 3 && q.parse::<u16>().map_or(false, |v| v <= 255)) {
                    return false;
                }
                groups += 2;
            } else if !p.is_empty() && p.len() <= 4 && p.bytes().all(|b| b.is_ascii_hexdigit()) {
                groups += 1;
            } else {
                return false;
            }
        }
    }
    if compressed {
        groups < 8
    } else {
        groups == 8
    }
}

/// `new URL(spec)`: the URL's external form (what `toURI` then parses), or `None` where the
/// constructor throws `MalformedURLException`.
fn java_url(spec: &str) -> Option<String> {
    let mut s = spec.trim_matches(|c: char| c <= ' ');
    if s.len() >= 4 && s.is_char_boundary(4) && s[..4].eq_ignore_ascii_case("url:") {
        s = &s[4..];
    }
    if s.starts_with('#') {
        return None;
    }
    // The protocol: everything before the first `:`, if no `/` comes first.
    let colon = s.find(|c| c == ':' || c == '/').filter(|&i| s.as_bytes()[i] == b':')?;
    let protocol = &s[..colon];
    let mut chars = protocol.chars();
    if !chars.next().map_or(false, char::is_alphabetic) || !chars.all(|c| c.is_alphanumeric() || matches!(c, '.' | '+' | '-')) {
        return None;
    }
    let protocol = protocol.to_lowercase();
    if !PROTOCOLS.contains(&protocol.as_str()) {
        return None;
    }
    let rest = &s[colon + 1..];
    let (rest, reference) = match rest.find('#') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let mut out = format!("{protocol}:");
    match protocol.as_str() {
        "mailto" => {
            if rest.chars().all(char::is_whitespace) {
                return None;
            }
            out.push_str(rest);
        }
        "jar" => {
            // `jar:<url>!/<entry>`: the inner URL must itself be one.
            let bang = rest.rfind("!/")?;
            java_url(&rest[..bang])?;
            out.push_str(rest);
        }
        _ => {
            let (rest, query) = match rest.find('?') {
                Some(i) => (&rest[..i], Some(&rest[i + 1..])),
                None => (rest, None),
            };
            let mut path = rest;
            if rest.starts_with("//") && !rest.starts_with("////") {
                let after = &rest[2..];
                let end = after.find('/').unwrap_or(after.len());
                let authority = &after[..end];
                path = &after[end..];
                // The host and port: after the user info, if there is exactly one `@`.
                let host = match authority.find('@') {
                    Some(at) if authority.rfind('@') == Some(at) => Some(&authority[at + 1..]),
                    Some(_) => None,
                    None => Some(authority),
                };
                if let Some(host) = host {
                    let port = if host.starts_with('[') {
                        let close = host.find(']').filter(|&i| i > 2)?;
                        if !is_ipv6_literal(&host[1..close]) {
                            return None;
                        }
                        let after_host = &host[close + 1..];
                        if after_host.is_empty() {
                            None
                        } else {
                            Some(after_host.strip_prefix(':')?)
                        }
                    } else {
                        host.find(':').map(|i| &host[i + 1..])
                    };
                    // `Integer.parseInt`; a port below -1 is rejected.
                    if let Some(port) = port.filter(|p| !p.is_empty()) {
                        let digits = port.strip_prefix(['+', '-']).unwrap_or(port);
                        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                            return None;
                        }
                        let value: i64 = port.parse().ok().filter(|v: &i64| *v <= i32::MAX as i64 && *v >= i32::MIN as i64)?;
                        if value < -1 {
                            return None;
                        }
                    }
                }
                if !authority.is_empty() {
                    out.push_str("//");
                    out.push_str(authority);
                }
            }
            out.push_str(path);
            if let Some(q) = query {
                out.push('?');
                out.push_str(q);
            }
        }
    }
    if let Some(r) = reference {
        out.push('#');
        out.push_str(r);
    }
    Some(out)
}

const MARK: &str = "-_.!~*'()";

/// Characters `java.net.URI` lets through unescaped wherever escapes are allowed
/// (`URI.Parser.scanEscape`): visible ones beyond US-ASCII, `c > 128 && !isSpaceChar(c) &&
/// !isISOControl(c)`. (Java sees a supplementary character as two surrogates, which pass.)
fn is_other(c: char) -> bool {
    c as u32 > 128 && !crate::java::is_space_char(c) && !crate::java::is_iso_control(c)
}

/// `URI.Parser.checkChars` for a set that allows escapes: every character is unreserved, one
/// of `extra`, a `%XX` escape, or a visible non-ASCII character.
fn uri_chars(s: &str, extra: &str) -> bool {
    let b = s.as_bytes();
    let mut it = s.char_indices();
    while let Some((at, c)) = it.next() {
        if c.is_ascii_alphanumeric() || MARK.contains(c) || extra.contains(c) || is_other(c) {
            continue;
        }
        if c == '%' && b.get(at + 1).map_or(false, u8::is_ascii_hexdigit) && b.get(at + 2).map_or(false, u8::is_ascii_hexdigit) {
            it.next();
            it.next();
            continue;
        }
        return false;
    }
    true
}

const URIC: &str = ";/?:@&=+$,[]";

/// `new URI(s)` for the external form of a URL (so `s` starts with a valid scheme and `:`).
fn java_uri_ok(s: &str) -> bool {
    let Some(colon) = s.find(':') else { return false };
    let rest = &s[colon + 1..];
    let (rest, fragment) = match rest.find('#') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    if fragment.map_or(false, |f| !uri_chars(f, URIC)) {
        return false;
    }
    if !rest.starts_with('/') {
        // Opaque: a scheme-specific part is required.
        return !rest.is_empty() && uri_chars(rest, URIC);
    }
    let (hier, query) = match rest.find('?') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let mut path = hier;
    if let Some(after) = hier.strip_prefix("//") {
        let end = after.find('/').unwrap_or(after.len());
        let authority = &after[..end];
        path = &after[end..];
        if authority.is_empty() {
            // An empty authority is allowed only before a path, query or fragment.
            if path.is_empty() && query.is_none() && fragment.is_none() {
                return false;
            }
        } else if !uri_chars(authority, "$,;:@&=+") {
            // Not a registry-based authority: it must be a server with an IPv6 address,
            // `[userinfo@]"["address"]"[":"port]`.
            let host = match authority.rfind('@') {
                Some(at) => {
                    if !uri_chars(&authority[..at], ";:&=+$,") {
                        return false;
                    }
                    &authority[at + 1..]
                }
                None => authority,
            };
            let Some(inner) = host.strip_prefix('[') else { return false };
            let Some(close) = inner.find(']') else { return false };
            if !is_ipv6_literal(&inner[..close]) {
                return false;
            }
            // A scope id after `%` (`URI.Parser.parseServer`): at least one character, each a
            // letter, a digit, `_` or `.`; no escapes.
            if let Some(pct) = inner[..close].find('%') {
                let scope = &inner[pct + 1..close];
                if scope.is_empty() || !scope.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') {
                    return false;
                }
            }
            match inner[close + 1..].strip_prefix(':') {
                Some(port) => {
                    if !port.bytes().all(|b| b.is_ascii_digit()) {
                        return false;
                    }
                }
                None => {
                    if !inner[close + 1..].is_empty() {
                        return false;
                    }
                }
            }
        }
    }
    uri_chars(path, ":@&=+$,;/") && query.map_or(true, |q| uri_chars(q, URIC))
}

/// Whether the last word of the text is a URL, as `java.net.URL(word).toURI()` judges it.
///
/// Ported from the JDK's `URL`, `URLStreamHandler.parseURL` and `URI.Parser`. Not ported: the
/// post-check of the host for the handful of Unicode look-alikes of `.`, `/`, `:` and `@`
/// (`IPAddressUtil.checkAuthority`), and IPv6 literals are validated by shape only.
fn last_argument_matches_url(text: &str) -> bool {
    // `trimEnd()` (Kotlin's `Char.isWhitespace`), then the last piece of `split(Regex("\\s+"))`.
    let last = text.trim_end_matches(crate::java::kotlin_is_whitespace).rsplit(|c| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')).next().unwrap_or("");
    match java_url(last) {
        Some(external) => java_uri_ok(&external),
        None => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let pattern = cfg.str("endOfSentenceFormat", DEFAULT_FORMAT);
        self.end_of_sentence_format = if pattern == DEFAULT_FORMAT {
            Format::Default
        } else {
            match Regex::new(&pattern) {
                Ok(r) => Format::Pattern(r),
                Err(_) => Format::Unsupported,
            }
        };
    }

    fn kinds(&self) -> &'static [K] {
        DECLARATIONS
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let format = &self.end_of_sentence_format;
        if let Format::Unsupported = format {
            return;
        }
        let Some(doc) = doc_comment(f, n) else { return };
        let c = f.lexed.comments[doc];
        let at = kdoc::with_default_section(f.src, c.start, c.end, |start, text| {
            // `text.isEmpty()` is already ruled out: `with_default_section` does not call back.
            let matches = match format {
                Format::Default => default_format_matches(text),
                Format::Pattern(r) => r.contains_match(text),
                Format::Unsupported => true,
            };
            if starts_with_html_tag(text) || matches || last_argument_matches_url(text) {
                None
            } else {
                Some(start)
            }
        })
        .flatten();
        if let Some(at) = at {
            // `Entity.from(defaultSection)`: the section is inside the declaration.
            out.at(n, at, "The first sentence of this KDoc does not end with the correct punctuation.");
            if let Some((s, e)) = crate::signature::kdoc_default_section(f.src, c.start, c.end) {
                out.sig_span(s, e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Differential test against `java.net.URL(x).toURI()` itself: `URL_CASES` names a file of
    /// words, one per line, `URL_DUMP` the file to write the verdicts to.
    #[test]
    fn dump_url_verdicts() {
        let (Ok(cases), Ok(dump)) = (std::env::var("URL_CASES"), std::env::var("URL_DUMP")) else { println!("url cases: skipped (URL_CASES and URL_DUMP, files made with a JVM, are not set)"); return };
        let src = std::fs::read_to_string(cases).unwrap();
        let mut out = String::new();
        for line in src.lines() {
            let ok = java_url(line).map_or(false, |external| java_uri_ok(&external));
            out.push_str(&format!("{} {}\n", ok as u8, line));
        }
        std::fs::write(dump, out).unwrap();
    }

    /// The answers of `java.util.regex.Pattern` for the default pattern.
    #[test]
    fn default_format_by_hand() {
        let java = [
            (true, "Ends."),
            (false, "Ends"),
            (true, "Ends:"),
            (true, "a. b"),
            (false, "a.b"),
            (true, "a.<b"),
            (true, "a!\tb"),
            (true, "a?\nb"),
            (true, "end.\n"),
            (true, "end:\r\n"),
            (true, "end?\u{2028}"),
            (true, "end.\n\n"),
            (false, "x:y"),
            (false, ""),
            (true, "."),
            (true, "a.\x0cb"),
            (true, "end:\u{85}"),
            (false, "end:\n\n"),
            (true, "end:\r"),
            (false, "end:\r\r"),
        ];
        for (want, t) in java {
            assert_eq!(default_format_matches(t), want, "{t:?}");
        }
    }

    #[test]
    fn urls() {
        for ok in ["https://example.com", "http://example.com/a/b?c=d#e", "http:foo", "file:///tmp/x", "mailto:a@b.c", "https://example.com:8080/x", "HTTPS://EXAMPLE.COM", "http://[::1]:80/x", "ftp://user:pw@host/x", "http:///foo"] {
            assert!(last_argument_matches_url(&format!("See {ok}")), "{ok}");
        }
        for bad in ["example.com", "htp://example.com", "http://example.com/a|b", "http://exa mple", "http://example.com:port/", "http:", "http://", "[text](https://example.com)", "https://example.com/%zz", "http://host:-2/", "", "word"] {
            assert!(!last_argument_matches_url(bad), "{bad}");
        }
    }
}
