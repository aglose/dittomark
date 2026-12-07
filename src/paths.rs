//! Paths the same way on every platform: canonical paths without Windows' `\\?\` prefix, and the
//! entries of a classpath list whatever separator it was written with.

use std::path::{Path, PathBuf};

/// `p` made absolute and canonical, as `Path::canonicalize`, but on Windows without the `\\?\`
/// prefix it adds: in such a path `/` is not a separator, so `root.join("app/src")` names nothing,
/// and it never shares a prefix with a path that lacks it. (A `\\?\UNC\` path is kept as it is.)
pub fn canonical(p: &Path) -> std::io::Result<PathBuf> {
    p.canonicalize().map(plain)
}

/// `p` without Windows' `\\?\` prefix (see `canonical`); unchanged elsewhere.
pub fn plain(p: PathBuf) -> PathBuf {
    if !cfg!(windows) {
        return p;
    }
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")).filter(|s| !s.starts_with("UNC")) {
        Some(s) => PathBuf::from(s),
        None => p,
    }
}

/// The entries of a classpath list: one per line, or several on a line joined by `:` (Unix) or
/// `;` (Windows). A drive letter's colon (`C:/libs/a.jar`, `C:\libs\a.jar`) is part of its path.
pub fn classpath_entries(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for line in text.lines() {
        for part in line.split(';') {
            let b = part.as_bytes();
            let mut start = 0;
            for i in 0..b.len() {
                if b[i] != b':' {
                    continue;
                }
                let seg = part[start..i].trim_start();
                let drive = seg.len() == 1 && seg.as_bytes()[0].is_ascii_alphabetic() && matches!(b.get(i + 1), Some(b'/' | b'\\'));
                if drive {
                    continue;
                }
                out.push(&part[start..i]);
                start = i + 1;
            }
            out.push(&part[start..]);
        }
    }
    out.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classpath_lists_of_every_platform() {
        assert_eq!(classpath_entries("/a/x.jar:/b/y.jar\n/c/z.jmod\n"), ["/a/x.jar", "/b/y.jar", "/c/z.jmod"]);
        assert_eq!(classpath_entries("C:/a/x.jar\nD:\\b\\y.jar\r\n"), ["C:/a/x.jar", "D:\\b\\y.jar"]);
        assert_eq!(classpath_entries("C:/a/x.jar;D:/b/y.jar"), ["C:/a/x.jar", "D:/b/y.jar"]);
        assert_eq!(classpath_entries("C:/a/x.jar:D:/b/y.jar"), ["C:/a/x.jar", "D:/b/y.jar"]);
        assert_eq!(classpath_entries("  \n"), Vec::<&str>::new());
    }

    #[test]
    fn plain_keeps_other_paths() {
        let p = PathBuf::from("/tmp/x");
        assert_eq!(plain(p.clone()), p);
    }
}
