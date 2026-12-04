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

use crate::regex::Regex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One parsed `.editorconfig`.
pub struct EcFile {
    pub root: bool,
    sections: Vec<Section>,
}

struct Section {
    /// `None`: a glob dittomark could not translate; it matches nothing.
    glob: Option<Regex>,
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

    fn set(&mut self, key: &str, value: &str) {
        match self.map.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = value.to_string(),
            None => self.map.push((key.to_string(), value.to_string())),
        }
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
                f.sections.push(Section { glob: glob_regex(glob), props: Vec::new() });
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

/// The `.editorconfig` files of a run, each read once.
#[derive(Default)]
pub struct EditorConfigs {
    files: Mutex<HashMap<PathBuf, Option<Arc<EcFile>>>>,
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

    /// The properties in effect for the file at `path` (absolute).
    pub fn props_for(&self, path: &Path) -> Arc<Props> {
        let mut chain: Vec<(PathBuf, Arc<EcFile>)> = Vec::new();
        let mut dir = path.parent();
        while let Some(d) = dir {
            if let Some(f) = self.file_in(d) {
                let root = f.root;
                chain.push((d.to_path_buf(), f));
                if root {
                    break;
                }
            }
            dir = d.parent();
        }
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

/// An EditorConfig glob as a regular expression over the path from the `.editorconfig`'s
/// directory.
pub fn glob_regex(glob: &str) -> Option<Regex> {
    let anchored = glob.contains('/');
    let body = glob.strip_prefix('/').unwrap_or(glob);
    let mut re = String::from(if anchored { "^" } else { "^(?:.*/)?" });
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    // Open `{` groups: whether each is an alternation (so `,` is `|`).
    let mut braces: Vec<bool> = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if i + 1 < chars.len() => {
                push_literal(&mut re, chars[i + 1]);
                i += 2;
                continue;
            }
            '*' => {
                if i + 1 < chars.len() && chars[i + 1] == '*' {
                    re.push_str(".*");
                    i += 2;
                    continue;
                }
                re.push_str("[^/]*");
            }
            '?' => re.push_str("[^/]"),
            '[' => {
                // A class runs to the next unescaped `]`; one that holds a `/` or never closes is
                // literal text.
                let mut j = i + 1;
                let mut class = String::new();
                if j < chars.len() && (chars[j] == '!' || chars[j] == '^') {
                    class.push('^');
                    j += 1;
                }
                let mut closed = false;
                while j < chars.len() {
                    match chars[j] {
                        ']' if !class.is_empty() && class != "^" => {
                            closed = true;
                            break;
                        }
                        ']' => class.push_str("\\]"),
                        '/' => break,
                        '\\' if j + 1 < chars.len() => {
                            class.push('\\');
                            class.push(chars[j + 1]);
                            j += 1;
                        }
                        '[' => class.push_str("\\["),
                        ch => class.push(ch),
                    }
                    j += 1;
                }
                if closed {
                    re.push('[');
                    re.push_str(&class);
                    re.push(']');
                    i = j + 1;
                    continue;
                }
                re.push_str("\\[");
            }
            '{' => {
                // `{n1..n2}`: an integer in the range.
                if let Some(close) = chars[i..].iter().position(|&c| c == '}') {
                    let inner: String = chars[i + 1..i + close].iter().collect();
                    if let Some((a, b)) = inner.split_once("..") {
                        if let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>()) {
                            let (lo, hi) = (a.min(b), a.max(b));
                            if hi - lo > 10_000 {
                                return None;
                            }
                            re.push_str("(?:");
                            for (k, n) in (lo..=hi).enumerate() {
                                if k > 0 {
                                    re.push('|');
                                }
                                re.push_str(&n.to_string());
                            }
                            re.push(')');
                            i += close + 1;
                            continue;
                        }
                    }
                    // A group without a comma at its own level is literal (`{single}`).
                    let mut depth = 0;
                    let mut comma = false;
                    for &ch in &chars[i + 1..] {
                        match ch {
                            '{' => depth += 1,
                            '}' if depth == 0 => break,
                            '}' => depth -= 1,
                            ',' if depth == 0 => comma = true,
                            _ => {}
                        }
                    }
                    if comma {
                        braces.push(true);
                        re.push_str("(?:");
                    } else {
                        braces.push(false);
                        re.push_str("\\{");
                    }
                } else {
                    re.push_str("\\{");
                }
            }
            '}' => match braces.pop() {
                Some(true) => re.push(')'),
                Some(false) => re.push_str("\\}"),
                None => re.push_str("\\}"),
            },
            ',' if braces.last() == Some(&true) => re.push('|'),
            c => push_literal(&mut re, c),
        }
        i += 1;
    }
    if !braces.is_empty() {
        return None;
    }
    re.push('$');
    Regex::new(&re).ok()
}

fn push_literal(re: &mut String, c: char) {
    if "\\^$.|?*+()[]{}".contains(c) {
        re.push('\\');
    }
    re.push(c);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(glob: &str, path: &str) -> bool {
        glob_regex(glob).is_some_and(|r| r.matches(path))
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
