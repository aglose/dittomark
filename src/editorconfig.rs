//! `.editorconfig`, read as ktlint reads it (through ec4j): the files from a source file's directory
//! upward, stopping at one that says `root = true`; in each, the sections whose glob matches the
//! file; nearer files override farther ones, and within a file a later section overrides an
//! earlier one. A property set to `unset` reads as absent (`get`), but stays visible (`raw`): some
//! of ktlint's rules turn themselves off on `indent_size = unset`.
//!
//! Glob syntax (the EditorConfig specification, as ec4j implements it): `*` any characters but
//! `/`, `**` any characters, `?` one character but `/`, `[abc]` / `[!abc]` / `[a-z]`, `{a,b}`
//! (nested), `{n1..n2}` an integer in a range, `\` escapes. A glob without `/` matches the file's
//! name in any directory below the `.editorconfig`; one with `/` is anchored at that directory.
//!
//! Each `.editorconfig` is parsed once per run and kept; the properties of a file are resolved
//! when the file is checked.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One parsed `.editorconfig`.
pub struct EcFile {
    pub root: bool,
    sections: Vec<Section>,
}

struct Section {
    /// `None`: a glob greenlight could not read; it matches nothing.
    glob: Option<Glob>,
    props: Vec<(String, String)>,
}

/// The properties in effect for one file: keys lowercased, values as written (trimmed).
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Props {
    pub map: Vec<(String, String)>,
}

impl Props {
    /// A property's value; `None` when absent or `unset`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.raw(key).filter(|v| !v.eq_ignore_ascii_case("unset"))
    }

    /// A property's value as written, `unset` included.
    pub fn raw(&self, key: &str) -> Option<&str> {
        self.map.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        match self.map.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = value.to_string(),
            None => self.map.push((key.to_string(), value.to_string())),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.map.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

impl EcFile {
    pub fn parse(text: &str) -> EcFile {
        let mut f = EcFile { root: false, sections: Vec::new() };
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let glob = &line[1..line.len() - 1];
                f.sections.push(Section { glob: Glob::new(glob), props: Vec::new() });
                continue;
            }
            let Some(eq) = line.find('=') else { continue };
            let key = line[..eq].trim().to_ascii_lowercase();
            let value = line[eq + 1..].trim().to_string();
            match f.sections.last_mut() {
                Some(s) => s.props.push((key, value)),
                None => {
                    if key == "root" {
                        f.root = value.eq_ignore_ascii_case("true");
                    }
                }
            }
        }
        for s in &mut f.sections {
            apply_defaults(&mut s.props);
        }
        f
    }

    /// Apply this file's sections that match `rel` (the path from this file's directory, with `/`).
    fn apply(&self, rel: &str, props: &mut Props) {
        for s in &self.sections {
            if s.glob.as_ref().is_some_and(|g| g.matches(rel)) {
                for (k, v) in &s.props {
                    props.set(k, v);
                }
            }
        }
    }
}

/// What ec4j adds to a section when it ends (`Section.Builder.applyDefaults`), from the section's
/// own properties alone: `indent_style = tab` without an `indent_size` sets `indent_size = tab`; an
/// `indent_size` other than `tab` without a `tab_width` sets `tab_width` to it; and `indent_size =
/// tab` with a `tab_width` takes the width's value (`unset` too). `tab` is compared as written.
fn apply_defaults(props: &mut Vec<(String, String)>) {
    let last = |props: &[(String, String)], key: &str| props.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let style = last(props, "indent_style");
    let mut size = last(props, "indent_size");
    let mut width = last(props, "tab_width");
    if style.as_deref() == Some("tab") && size.is_none() {
        size = Some("tab".to_string());
        props.push(("indent_size".to_string(), "tab".to_string()));
    }
    if let Some(s) = size.as_ref().filter(|s| *s != "tab") {
        if width.is_none() {
            width = Some(s.clone());
            props.push(("tab_width".to_string(), s.clone()));
        }
    }
    if size.as_deref() == Some("tab") {
        if let Some(w) = width {
            props.push(("indent_size".to_string(), w));
        }
    }
}

type Chain = Vec<(PathBuf, Arc<EcFile>)>;

/// The `.editorconfig` files of a run, each read once.
#[derive(Default)]
pub struct EditorConfigs {
    files: Mutex<HashMap<PathBuf, Option<Arc<EcFile>>>>,
    /// For each directory, the `.editorconfig` files that apply to what is in it, nearest first.
    chains: Mutex<HashMap<PathBuf, Arc<Chain>>>,
    /// Resolved properties, shared between files that get the same.
    interned: Mutex<Vec<Arc<Props>>>,
}

impl EditorConfigs {
    fn file_in(&self, dir: &Path) -> Option<Arc<EcFile>> {
        if let Some(f) = self.files.lock().unwrap().get(dir) {
            return f.clone();
        }
        let parsed = std::fs::read_to_string(dir.join(".editorconfig")).ok().map(|t| Arc::new(EcFile::parse(&t)));
        self.files.lock().unwrap().insert(dir.to_path_buf(), parsed.clone());
        parsed
    }

    fn chain(&self, dir: &Path) -> Arc<Chain> {
        if let Some(c) = self.chains.lock().unwrap().get(dir) {
            return c.clone();
        }
        let mut chain: Chain = Vec::new();
        let mut at = Some(dir);
        while let Some(d) = at {
            if let Some(f) = self.file_in(d) {
                let root = f.root;
                chain.push((d.to_path_buf(), f));
                if root {
                    break;
                }
            }
            at = d.parent();
        }
        let chain = Arc::new(chain);
        self.chains.lock().unwrap().insert(dir.to_path_buf(), chain.clone());
        chain
    }

    /// The properties in effect for the file at `path` (absolute).
    pub fn props_for(&self, path: &Path) -> Arc<Props> {
        let chain = match path.parent() {
            Some(d) => self.chain(d),
            None => Arc::new(Vec::new()),
        };
        let mut props = Props::default();
        for (d, f) in chain.iter().rev() {
            let Ok(rel) = path.strip_prefix(d) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            f.apply(&rel, &mut props);
        }
        let mut interned = self.interned.lock().unwrap();
        if let Some(p) = interned.iter().find(|p| ***p == props) {
            return p.clone();
        }
        let p = Arc::new(props);
        interned.push(p.clone());
        p
    }
}

/// An EditorConfig glob, its `{…}` groups expanded into alternatives once, matched without a
/// regular expression: a glob without `/` against the file's name (equivalent to matching it in
/// any directory), one with `/` against the whole path from the `.editorconfig`'s directory.
pub struct Glob {
    anchored: bool,
    alts: Vec<Vec<Pat>>,
}

#[derive(Clone, Debug, PartialEq)]
enum Pat {
    Lit(char),
    /// `*`: any characters but `/`.
    Star,
    /// `**`: any characters.
    StarStar,
    /// `?`: one character but `/`.
    Any,
    /// `[…]`: (negated, ranges).
    Class(bool, Vec<(char, char)>),
}

impl Glob {
    pub fn new(glob: &str) -> Option<Glob> {
        let anchored = glob.contains('/');
        let body = glob.strip_prefix('/').unwrap_or(glob);
        let chars: Vec<char> = body.chars().collect();
        let mut alts = Vec::new();
        expand(&chars, &mut Vec::new(), &mut alts, 0)?;
        Some(Glob { anchored, alts })
    }

    /// Whether the path (relative to the `.editorconfig`'s directory, with `/`) matches.
    pub fn matches(&self, rel: &str) -> bool {
        let target = if self.anchored { rel } else { rel.rsplit('/').next().unwrap_or(rel) };
        let t: Vec<char> = target.chars().collect();
        self.alts.iter().any(|p| match_at(p, &t))
    }
}

/// Expand `chars` (with `{a,b}` and `{n1..n2}` groups) into plain patterns, appending each to
/// `out` after `prefix`. `None` when a group never closes or there are too many alternatives.
fn expand(chars: &[char], prefix: &mut Vec<Pat>, out: &mut Vec<Vec<Pat>>, depth: usize) -> Option<()> {
    if depth > 16 || out.len() > 10_000 {
        return None;
    }
    let mut i = 0;
    let base = prefix.len();
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if i + 1 < chars.len() => {
                prefix.push(Pat::Lit(chars[i + 1]));
                i += 2;
                continue;
            }
            '*' => {
                if i + 1 < chars.len() && chars[i + 1] == '*' {
                    prefix.push(Pat::StarStar);
                    i += 2;
                    continue;
                }
                prefix.push(Pat::Star);
            }
            '?' => prefix.push(Pat::Any),
            '[' => {
                // A class runs to the next unescaped `]`; one that holds a `/` or never closes is
                // literal text.
                let mut j = i + 1;
                let neg = j < chars.len() && (chars[j] == '!' || chars[j] == '^');
                if neg {
                    j += 1;
                }
                let mut items: Vec<char> = Vec::new();
                let mut closed = false;
                while j < chars.len() {
                    match chars[j] {
                        ']' if !items.is_empty() => {
                            closed = true;
                            break;
                        }
                        '/' => break,
                        '\\' if j + 1 < chars.len() => {
                            items.push(chars[j + 1]);
                            j += 1;
                        }
                        ch => items.push(ch),
                    }
                    j += 1;
                }
                if closed {
                    let mut ranges = Vec::new();
                    let mut k = 0;
                    while k < items.len() {
                        if k + 2 < items.len() && items[k + 1] == '-' {
                            ranges.push((items[k], items[k + 2]));
                            k += 3;
                        } else {
                            ranges.push((items[k], items[k]));
                            k += 1;
                        }
                    }
                    prefix.push(Pat::Class(neg, ranges));
                    i = j + 1;
                    continue;
                }
                prefix.push(Pat::Lit('['));
            }
            '{' => {
                // The matching `}` at this level, and the top-level commas inside.
                let mut d = 0;
                let mut close = None;
                let mut commas = Vec::new();
                let mut k = i + 1;
                while k < chars.len() {
                    match chars[k] {
                        '\\' => k += 1,
                        '{' => d += 1,
                        '}' if d == 0 => {
                            close = Some(k);
                            break;
                        }
                        '}' => d -= 1,
                        ',' if d == 0 => commas.push(k),
                        _ => {}
                    }
                    k += 1;
                }
                let close = close?;
                let inner: String = chars[i + 1..close].iter().collect();
                let rest = &chars[close + 1..];
                if let Some((a, b)) = inner.split_once("..") {
                    if let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>()) {
                        let (lo, hi) = (a.min(b), a.max(b));
                        if hi - lo > 1000 {
                            return None;
                        }
                        for n in lo..=hi {
                            let mut p = prefix.clone();
                            p.extend(n.to_string().chars().map(Pat::Lit));
                            expand(rest, &mut p, out, depth + 1)?;
                        }
                        prefix.truncate(base);
                        return Some(());
                    }
                }
                if commas.is_empty() {
                    // `{single}` is literal.
                    prefix.push(Pat::Lit('{'));
                    i += 1;
                    continue;
                }
                let mut bounds = vec![i];
                bounds.extend(&commas);
                bounds.push(close);
                for w in bounds.windows(2) {
                    let mut alt: Vec<char> = chars[w[0] + 1..w[1]].to_vec();
                    alt.extend_from_slice(rest);
                    let mut p = prefix.clone();
                    expand(&alt, &mut p, out, depth + 1)?;
                }
                prefix.truncate(base);
                return Some(());
            }
            c => prefix.push(Pat::Lit(c)),
        }
        i += 1;
    }
    out.push(prefix.clone());
    prefix.truncate(base);
    Some(())
}

/// A plain pattern against the whole of `t`.
fn match_at(p: &[Pat], t: &[char]) -> bool {
    match p.first() {
        None => t.is_empty(),
        Some(Pat::Lit(c)) => t.first() == Some(c) && match_at(&p[1..], &t[1..]),
        Some(Pat::Any) => t.first().is_some_and(|&c| c != '/') && match_at(&p[1..], &t[1..]),
        Some(Pat::Class(neg, ranges)) => {
            t.first().is_some_and(|&c| c != '/' && ranges.iter().any(|&(a, b)| a <= c && c <= b) != *neg) && match_at(&p[1..], &t[1..])
        }
        Some(Pat::Star) => {
            let mut k = 0;
            loop {
                if match_at(&p[1..], &t[k..]) {
                    return true;
                }
                if k == t.len() || t[k] == '/' {
                    return false;
                }
                k += 1;
            }
        }
        Some(Pat::StarStar) => (0..=t.len()).any(|k| match_at(&p[1..], &t[k..])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(glob: &str, path: &str) -> bool {
        Glob::new(glob).is_some_and(|g| g.matches(path))
    }

    #[test]
    fn globs() {
        assert!(m("*", "a/b/C.kt"));
        assert!(m("*.{kt,kts}", "src/main/A.kt"));
        assert!(m("*.{kt,kts}", "build.gradle.kts"));
        assert!(!m("*.{kt,kts}", "A.java"));
        assert!(m("src/**/*.kt", "src/main/kotlin/A.kt"));
        assert!(!m("src/*.kt", "src/main/A.kt"));
        assert!(m("/src/*.kt", "src/A.kt"));
        assert!(m("**/test/**.kt", "app/src/test/x/A.kt"));
        assert!(m("[ab].kt", "x/a.kt"));
        assert!(!m("[!ab].kt", "x/a.kt"));
        assert!(m("file{1..3}.kt", "file2.kt"));
        assert!(!m("file{1..3}.kt", "file4.kt"));
        assert!(m("{a,{b,c}}.kt", "c.kt"));
        assert!(m("{single}.kt", "{single}.kt"));
        assert!(m("{*.gradle.kts,*.kt,*.kts,*.main.kts}", "app/build.gradle.kts"));
        assert!(m("**/generated/**", "a/generated/b/C.kt"));
        assert!(!m("**/generated/**", "a/gen/C.kt"));
        assert!(m("{a,b}{1..2}.kt", "b2.kt"));
        assert!(m("[a-c]?.kt", "bx.kt"));
        assert!(!m("[a-c]?.kt", "dx.kt"));
    }

    #[test]
    fn a_section_s_indent_defaults() {
        let of = |text: &str| {
            let mut p = Props::default();
            EcFile::parse(text).apply("A.kt", &mut p);
            (p.raw("indent_size").map(str::to_string), p.raw("tab_width").map(str::to_string))
        };
        let s = |a: &str, b: &str| (Some(a.to_string()), Some(b.to_string()));
        assert_eq!(of("[*]\nindent_size = tab\ntab_width = 2\n"), s("2", "2"));
        assert_eq!(of("[*]\ntab_width = unset\nindent_size = tab\n"), s("unset", "unset"));
        assert_eq!(of("[*]\nindent_size = TAB\ntab_width = 2\n"), s("TAB", "2"));
        assert_eq!(of("[*]\nindent_size = 3\n"), s("3", "3"));
        // Each section by itself: the width of another section does not count, and a tab style
        // sets the size over an earlier section's.
        assert_eq!(of("[*]\ntab_width = 2\n[*.kt]\nindent_size = tab\n"), s("tab", "2"));
        assert_eq!(of("[*]\nindent_size = unset\n[*.kt]\nindent_style = tab\n"), s("tab", "unset"));
        assert_eq!(of("[*]\nindent_style = tab\nindent_size = unset\n"), s("unset", "unset"));
    }

    #[test]
    fn sections_and_precedence() {
        let f = EcFile::parse("root = true\n[*]\nindent_size = 2\nmax_line_length = 80\n[*.kt]\nindent_size = 4\nmax_line_length = unset\n");
        assert!(f.root);
        let mut p = Props::default();
        f.apply("a/B.kt", &mut p);
        assert_eq!(p.get("indent_size"), Some("4"));
        assert_eq!(p.get("max_line_length"), None);
        assert_eq!(p.raw("max_line_length"), Some("unset"));
    }
}
