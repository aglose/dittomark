//! Portable paths in the model: a path under the Gradle user home, the Android SDK or the JDK is
//! written with a placeholder for that directory, and read back under the reading machine's own.
//!
//! | Placeholder         | Read from                                    | Default when unset                    |
//! |---------------------|----------------------------------------------|---------------------------------------|
//! | `$GRADLE_USER_HOME` | `GRADLE_USER_HOME`                           | `~/.gradle`                           |
//! | `$ANDROID_HOME`     | `ANDROID_HOME`, else `ANDROID_SDK_ROOT`      | Android Studio's: `~/Library/Android/sdk` (macOS), `~/Android/Sdk` (Linux), `%LOCALAPPDATA%\Android\Sdk` (Windows) |
//! | `$JAVA_HOME`        | `JAVA_HOME`                                  | none                                  |
//!
//! `~` is `HOME` (`USERPROFILE` on Windows, then `HOME`). An empty variable counts as unset.
//!
//! A path is written with a placeholder when it starts with that directory (a whole path
//! component; the longest of the three wins, so a JDK Gradle downloaded into `~/.gradle/jdks` that
//! is `JAVA_HOME` is `$JAVA_HOME/…`). What follows is written with `/`. Windows paths (a drive
//! letter, or `\\server`) match whatever their case and separators: `C:\Users\x\.gradle` matches
//! `c:/users/x/.gradle/caches/…`. Other paths are written as they are, and a model of absolute
//! paths only (as every model before format version 2) reads as before.
//!
//! On reading, `$NAME/rest` becomes the directory followed by `rest`, with the directory's
//! separator (`\` when it has one). A placeholder whose variable is not set here (and has no
//! default) stays as it is written: the file is then not found, and `check` says which variable
//! is missing.
//!
//! ```
//! use dittomark::model::portable::Homes;
//! use std::path::Path;
//!
//! let writer = Homes::from_lookup(|name| (name == "GRADLE_USER_HOME").then(|| "/home/ci/.gradle".to_string()), false);
//! let reader = Homes::from_lookup(|name| (name == "GRADLE_USER_HOME").then(|| r"C:\Users\me\.gradle".to_string()), true);
//! let written = writer.portable(Path::new("/home/ci/.gradle/caches/a.jar"));
//! assert_eq!(written, "$GRADLE_USER_HOME/caches/a.jar");
//! assert_eq!(reader.expand(&written), Path::new(r"C:\Users\me\.gradle\caches\a.jar"));
//! ```

use std::path::{Path, PathBuf};

/// The placeholders, in the order they are documented.
pub const NAMES: [&str; 3] = ["GRADLE_USER_HOME", "ANDROID_HOME", "JAVA_HOME"];

/// The directories the placeholders stand for on one machine.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Homes {
    /// Each known directory: its placeholder name, the directory as the environment says it, and
    /// other spellings of it a path may start with (its canonical form, when that differs).
    homes: Vec<(&'static str, String, Vec<String>)>,
}

impl Homes {
    /// No directory known: paths are written and read as they are.
    pub fn none() -> Homes {
        Homes::default()
    }

    /// This process's environment, with the defaults above for this platform. A directory that
    /// exists is also matched under its canonical path (a `JAVA_HOME` that is a symbolic link).
    pub fn from_env() -> Homes {
        let mut h = Homes::from_lookup_on(|name| std::env::var(name).ok(), Os::this());
        for (_, dir, also) in &mut h.homes {
            if let Ok(c) = crate::paths::canonical(Path::new(dir.as_str())) {
                let c = c.to_string_lossy().into_owned();
                if c != *dir {
                    also.push(c);
                }
            }
        }
        h
    }

    /// The directories as the variables `var` looks up say, with the defaults of Windows
    /// (`windows`) or of Linux. For tests, and for reading another machine's model.
    pub fn from_lookup(var: impl Fn(&str) -> Option<String>, windows: bool) -> Homes {
        Homes::from_lookup_on(var, if windows { Os::Windows } else { Os::Linux })
    }

    fn from_lookup_on(var: impl Fn(&str) -> Option<String>, os: Os) -> Homes {
        let var = |name: &str| var(name).filter(|v| !v.trim().is_empty());
        let user_home = match os {
            Os::Windows => var("USERPROFILE").or_else(|| var("HOME")),
            _ => var("HOME"),
        };
        let under = |base: &str, parts: &[&str]| {
            let sep = if base.contains('\\') || (os == Os::Windows && !base.contains('/')) { "\\" } else { "/" };
            let mut s = base.trim_end_matches(['/', '\\']).to_string();
            for p in parts {
                s.push_str(sep);
                s.push_str(p);
            }
            s
        };
        let gradle = var("GRADLE_USER_HOME").or_else(|| user_home.as_deref().map(|h| under(h, &[".gradle"])));
        let android = var("ANDROID_HOME").or_else(|| var("ANDROID_SDK_ROOT")).or_else(|| match os {
            Os::Windows => var("LOCALAPPDATA").map(|l| under(&l, &["Android", "Sdk"])),
            Os::Mac => user_home.as_deref().map(|h| under(h, &["Library", "Android", "sdk"])),
            Os::Linux => user_home.as_deref().map(|h| under(h, &["Android", "Sdk"])),
        });
        let java = var("JAVA_HOME");
        let mut homes = Vec::new();
        for (name, dir) in NAMES.into_iter().zip([gradle, android, java]) {
            if let Some(dir) = dir {
                // A root (`/`, `C:\`) would stand for every path.
                let t = trimmed(&dir);
                if !(t.is_empty() || (t.len() == 2 && is_windows_path(t))) {
                    homes.push((name, dir, Vec::new()));
                }
            }
        }
        Homes { homes }
    }

    /// The directory placeholder `name` (`"JAVA_HOME"`) stands for here, if any.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.homes.iter().find(|(n, _, _)| *n == name).map(|(_, d, _)| d.as_str())
    }

    /// `path` as the model writes it: with the placeholder of the longest directory it is under,
    /// the rest with `/`; else as it is.
    pub fn portable(&self, path: &Path) -> String {
        let text = path.to_string_lossy();
        let mut best: Option<(usize, &str, &str)> = None;
        for (name, dir, also) in &self.homes {
            for d in std::iter::once(dir).chain(also) {
                if let Some(rest) = strip_dir(&text, d) {
                    let len = text.len() - rest.len();
                    if best.is_none_or(|(l, _, _)| len > l) {
                        best = Some((len, name, rest));
                    }
                }
            }
        }
        match best {
            Some((_, name, rest)) => format!("${name}{}", rest.replace('\\', "/")),
            None => text.into_owned(),
        }
    }

    /// A path field of the model as this machine reads it: a placeholder replaced by its
    /// directory, if it is known here.
    pub fn expand(&self, field: &str) -> PathBuf {
        let Some((name, rest)) = placeholder(field) else { return PathBuf::from(field) };
        match self.get(name) {
            Some(dir) => {
                let base = dir.trim_end_matches(['/', '\\']);
                let rest = if dir.contains('\\') { rest.replace('/', "\\") } else { rest.to_string() };
                PathBuf::from(format!("{base}{rest}"))
            }
            None => PathBuf::from(field),
        }
    }

    /// The placeholder a path field starts with, if this machine has no directory for it.
    pub fn unknown(&self, field: &str) -> Option<&'static str> {
        placeholder(field).map(|(name, _)| name).filter(|name| self.get(name).is_none())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Os {
    Windows,
    Mac,
    Linux,
}

impl Os {
    fn this() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Mac
        } else {
            Os::Linux
        }
    }
}

/// `$NAME` and what follows it (empty, or starting with a separator), for a known placeholder.
fn placeholder(field: &str) -> Option<(&'static str, &str)> {
    let after = field.strip_prefix('$')?;
    NAMES.into_iter().find_map(|name| {
        let rest = after.strip_prefix(name)?;
        (rest.is_empty() || rest.starts_with(['/', '\\'])).then_some((name, rest))
    })
}

fn trimmed(dir: &str) -> &str {
    dir.trim_end_matches(['/', '\\'])
}

/// A Windows path: a drive letter (`C:`) or a UNC path (`\\server`).
fn is_windows_path(p: &str) -> bool {
    let b = p.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':') || p.starts_with("\\\\") || p.starts_with("//")
}

/// What follows directory `dir` in `path` (empty, or starting with a separator), if `path` is
/// `dir` or under it. Windows paths compare without case, `/` and `\` alike.
fn strip_dir<'p>(path: &'p str, dir: &str) -> Option<&'p str> {
    let dir = trimmed(dir);
    if dir.is_empty() {
        return None;
    }
    let windows = is_windows_path(dir);
    let (pb, db) = (path.as_bytes(), dir.as_bytes());
    if pb.len() < db.len() {
        return None;
    }
    let same = |a: u8, b: u8| {
        if windows {
            let sep = |c: u8| c == b'/' || c == b'\\';
            (sep(a) && sep(b)) || a.eq_ignore_ascii_case(&b)
        } else {
            a == b
        }
    };
    if !pb.iter().zip(db).all(|(&a, &b)| same(a, b)) {
        return None;
    }
    let rest = &path[dir.len()..];
    let boundary = rest.is_empty() || rest.starts_with('/') || (windows && rest.starts_with('\\'));
    boundary.then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string())
    }

    #[test]
    fn the_three_homes_and_their_defaults() {
        let h = Homes::from_lookup_on(env(&[("HOME", "/home/me")]), Os::Linux);
        assert_eq!(h.get("GRADLE_USER_HOME"), Some("/home/me/.gradle"));
        assert_eq!(h.get("ANDROID_HOME"), Some("/home/me/Android/Sdk"));
        assert_eq!(h.get("JAVA_HOME"), None);
        let h = Homes::from_lookup_on(env(&[("HOME", "/Users/me/")]), Os::Mac);
        assert_eq!(h.get("GRADLE_USER_HOME"), Some("/Users/me/.gradle"));
        assert_eq!(h.get("ANDROID_HOME"), Some("/Users/me/Library/Android/sdk"));
        let h = Homes::from_lookup_on(env(&[("USERPROFILE", r"C:\Users\me"), ("HOME", "/c/Users/me"), ("LOCALAPPDATA", r"C:\Users\me\AppData\Local")]), Os::Windows);
        assert_eq!(h.get("GRADLE_USER_HOME"), Some(r"C:\Users\me\.gradle"));
        assert_eq!(h.get("ANDROID_HOME"), Some(r"C:\Users\me\AppData\Local\Android\Sdk"));
        // The variables over the defaults; ANDROID_SDK_ROOT when ANDROID_HOME is not set; empty is unset.
        let h = Homes::from_lookup_on(env(&[("HOME", "/h"), ("GRADLE_USER_HOME", "/g"), ("ANDROID_HOME", ""), ("ANDROID_SDK_ROOT", "/sdk"), ("JAVA_HOME", "/jdk")]), Os::Linux);
        assert_eq!((h.get("GRADLE_USER_HOME"), h.get("ANDROID_HOME"), h.get("JAVA_HOME")), (Some("/g"), Some("/sdk"), Some("/jdk")));
        // A root would stand for every path.
        let h = Homes::from_lookup_on(env(&[("GRADLE_USER_HOME", "/"), ("JAVA_HOME", "C:\\")]), Os::Linux);
        assert_eq!(h, Homes::none());
    }

    #[test]
    fn unix_paths_round_trip() {
        let h = Homes::from_lookup_on(env(&[("HOME", "/home/me"), ("ANDROID_HOME", "/opt/sdk"), ("JAVA_HOME", "/home/me/.gradle/jdks/jdk-21")]), Os::Linux);
        let cases = [
            ("/home/me/.gradle/caches/modules-2/files-2.1/g/a/1/x/a-1.jar", "$GRADLE_USER_HOME/caches/modules-2/files-2.1/g/a/1/x/a-1.jar"),
            ("/opt/sdk/platforms/android-35/android.jar", "$ANDROID_HOME/platforms/android-35/android.jar"),
            // The longest directory wins.
            ("/home/me/.gradle/jdks/jdk-21/jmods/java.base.jmod", "$JAVA_HOME/jmods/java.base.jmod"),
            // A whole component only.
            ("/home/me/.gradle-old/a.jar", "/home/me/.gradle-old/a.jar"),
            ("/opt/sdk2/a.jar", "/opt/sdk2/a.jar"),
            ("/elsewhere/libs/a.jar", "/elsewhere/libs/a.jar"),
            ("/opt/sdk", "$ANDROID_HOME"),
        ];
        for (path, written) in cases {
            assert_eq!(h.portable(Path::new(path)), written, "{path}");
            assert_eq!(h.expand(written), PathBuf::from(path), "{written}");
        }
    }

    #[test]
    fn a_model_moves_between_machines() {
        let ci = Homes::from_lookup_on(env(&[("HOME", "/home/runner"), ("ANDROID_HOME", "/usr/local/lib/android/sdk"), ("JAVA_HOME", "/opt/hostedtoolcache/jdk/21")]), Os::Linux);
        let mac = Homes::from_lookup_on(env(&[("HOME", "/Users/me"), ("JAVA_HOME", "/Library/Java/jdk-21/Contents/Home")]), Os::Mac);
        let win = Homes::from_lookup_on(env(&[("USERPROFILE", r"C:\Users\me"), ("LOCALAPPDATA", r"C:\Users\me\AppData\Local"), ("JAVA_HOME", r"C:\jdk-21\")]), Os::Windows);
        let jar = ci.portable(Path::new("/home/runner/.gradle/caches/a.jar"));
        let boot = ci.portable(Path::new("/usr/local/lib/android/sdk/platforms/android-35/android.jar"));
        let jdk = ci.portable(Path::new("/opt/hostedtoolcache/jdk/21/jmods/java.base.jmod"));
        assert_eq!(mac.expand(&jar), PathBuf::from("/Users/me/.gradle/caches/a.jar"));
        assert_eq!(mac.expand(&boot), PathBuf::from("/Users/me/Library/Android/sdk/platforms/android-35/android.jar"));
        assert_eq!(mac.expand(&jdk), PathBuf::from("/Library/Java/jdk-21/Contents/Home/jmods/java.base.jmod"));
        assert_eq!(win.expand(&jar), PathBuf::from(r"C:\Users\me\.gradle\caches\a.jar"));
        assert_eq!(win.expand(&boot), PathBuf::from(r"C:\Users\me\AppData\Local\Android\Sdk\platforms\android-35\android.jar"));
        assert_eq!(win.expand(&jdk), PathBuf::from(r"C:\jdk-21\jmods\java.base.jmod"));
    }

    #[test]
    fn windows_paths_of_either_separator_and_any_case() {
        let back = Homes::from_lookup_on(env(&[("USERPROFILE", r"C:\Users\x")]), Os::Windows);
        let fwd = Homes::from_lookup_on(env(&[("GRADLE_USER_HOME", "C:/Users/x/.gradle")]), Os::Windows);
        for h in [&back, &fwd] {
            for path in [r"C:\Users\x\.gradle\caches\a.jar", "C:/Users/x/.gradle/caches/a.jar", r"c:\users\X\.GRADLE\caches\a.jar", r"C:\Users\x\.gradle/caches\a.jar"] {
                assert_eq!(h.portable(Path::new(path)), "$GRADLE_USER_HOME/caches/a.jar", "{path}");
            }
            assert_eq!(h.portable(Path::new(r"C:\Users\x\.gradlew\a.jar")), r"C:\Users\x\.gradlew\a.jar");
            assert_eq!(h.portable(Path::new(r"D:\Users\x\.gradle\a.jar")), r"D:\Users\x\.gradle\a.jar");
        }
        // Read back with the directory's own separator.
        assert_eq!(back.expand("$GRADLE_USER_HOME/caches/a.jar"), PathBuf::from(r"C:\Users\x\.gradle\caches\a.jar"));
        assert_eq!(fwd.expand("$GRADLE_USER_HOME/caches/a.jar"), PathBuf::from("C:/Users/x/.gradle/caches/a.jar"));
        // A model written on Windows reads on Linux.
        let linux = Homes::from_lookup_on(env(&[("HOME", "/home/x")]), Os::Linux);
        assert_eq!(linux.expand(&back.portable(Path::new(r"C:\Users\x\.gradle\caches\a.jar"))), PathBuf::from("/home/x/.gradle/caches/a.jar"));
        // Unix directories compare exactly.
        let unix = Homes::from_lookup_on(env(&[("GRADLE_USER_HOME", "/Home/x/.gradle")]), Os::Linux);
        assert_eq!(unix.portable(Path::new("/home/x/.gradle/a.jar")), "/home/x/.gradle/a.jar");
    }

    #[test]
    fn placeholders_that_are_not_known_here_stay() {
        let h = Homes::from_lookup_on(env(&[("HOME", "/home/me")]), Os::Linux);
        assert_eq!(h.expand("$JAVA_HOME/jmods/java.base.jmod"), PathBuf::from("$JAVA_HOME/jmods/java.base.jmod"));
        assert_eq!(h.unknown("$JAVA_HOME/jmods/java.base.jmod"), Some("JAVA_HOME"));
        assert_eq!(h.unknown("$GRADLE_USER_HOME/a.jar"), None);
        assert_eq!(h.unknown("/abs/a.jar"), None);
        // Not a placeholder: another name, or one that runs on.
        assert_eq!(h.expand("$GRADLE_USER_HOMES/a.jar"), PathBuf::from("$GRADLE_USER_HOMES/a.jar"));
        assert_eq!(h.expand("$HOME/a.jar"), PathBuf::from("$HOME/a.jar"));
        assert_eq!(h.unknown("$HOME/a.jar"), None);
        // Nothing known: as written.
        assert_eq!(Homes::none().portable(Path::new("/home/me/.gradle/a.jar")), "/home/me/.gradle/a.jar");
    }
}
