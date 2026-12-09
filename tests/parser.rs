//! The parser regression corpus: every `tests/parser/*.kt` (and `*.kts`, parsed as a script) has
//! beside it a `.tree`, the compiler's own tree for it (the PSI that detekt sees, written by
//! `tools/psidump` from the Kotlin compiler's parser), in `greenlight dump`'s format and with the
//! documented differences of greenlight's tree applied (`Name` nodes, no empty package directive,
//! … see docs/PORTING.md). greenlight's tree must print the same.
//!
//! Errors are compared by where they start (see `normalize`): where exactly the compiler's error
//! recovery places an empty error marker, or how it cuts skipped tokens into errors, is not
//! something a rule can see.

use greenlight::kotlin::{syntax, KtFile, KtWorkspace};
use std::path::Path;

/// The rendering compared: zero-width errors left out, `\u{…}` escapes read back (Java and Rust
/// escape different characters), and a run of errors (with whatever is inside them) as one line
/// at its start: the compiler makes an error of each token it skips, greenlight one of each statement
/// it skips.
fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut skip_deeper: Option<usize> = None;
    let mut last_error_indent: Option<usize> = None;
    for line in s.lines() {
        let indent = line.len() - line.trim_start().len();
        if let Some(d) = skip_deeper {
            if indent > d {
                continue;
            }
            skip_deeper = None;
        }
        let body = line.trim_start();
        if body.starts_with("Error ") {
            if body.ends_with(" \"\"") {
                continue;
            }
            skip_deeper = Some(indent);
            if last_error_indent == Some(indent) {
                continue;
            }
            last_error_indent = Some(indent);
            let pos = body.split(' ').nth(1).unwrap_or("");
            out.push_str(&format!("{}Error {pos} …\n", &line[..indent]));
            continue;
        }
        last_error_indent = None;
        out.push_str(&unescape(line));
        out.push('\n');
    }
    out
}

fn unescape(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(i) = rest.find("\\u{") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 3..];
        match tail.find('}').and_then(|j| u32::from_str_radix(&tail[..j], 16).ok().and_then(char::from_u32).map(|c| (j, c))) {
            Some((j, c)) => {
                out.push(c);
                rest = &tail[j + 1..];
            }
            None => {
                out.push_str("\\u{");
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn parser_corpus_matches_the_compiler() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parser");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    let mut ws = KtWorkspace::default();
    let (mut checked, mut failures) = (0, Vec::new());
    for p in files {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let script = name.ends_with(".kts");
        if !(name.ends_with(".kt") || script) {
            continue;
        }
        let src = std::fs::read(&p).unwrap();
        if script {
            ws.parse_script(&src);
        } else {
            ws.parse(&src);
        }
        let f = KtFile::new(&name, &src, &ws.lexed, &ws.tree);
        let ours = normalize(&syntax::dump(&f));
        let tree = p.with_file_name(format!("{name}.tree"));
        let theirs = normalize(&std::fs::read_to_string(&tree).unwrap_or_default());
        checked += 1;
        if ours != theirs {
            let (a, b): (Vec<_>, Vec<_>) = (theirs.lines().collect(), ours.lines().collect());
            let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
            failures.push(format!(
                "{name}: line {}\n  compiler: {}\n  greenlight:   {}",
                i + 1,
                a.get(i).unwrap_or(&"<end>"),
                b.get(i).unwrap_or(&"<end>")
            ));
        }
    }
    assert!(checked > 0, "no corpus files in {}", dir.display());
    assert!(failures.is_empty(), "trees that differ from the compiler's:\n{}", failures.join("\n"));
}
