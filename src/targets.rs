//! Targeted runs: the files a `check` or `fix` is about, when not the whole project.
//!
//! They come from paths on the command line, `--files-from FILE|-` and git (`--changed-since REF`,
//! `--staged`). The project root is then the nearest directory above them holding
//! `greenlight.toml`, `settings.gradle(.kts)` or `.git`, unless `--root` says.
//!
//! A targeted `check` still analyses the whole project by default (what crosses files, the
//! resolver and lint's project checks, needs all of it) and reports only the targeted files'
//! findings: exactly the findings the full run makes in those files. Only when no rule of the run
//! looks beyond the file it reports in (`Engine::files_independent`) are the other files skipped.
//!
//! In between, the other files are read for what the targeted files' findings may depend on:
//! their declarations (the resolver's world), the rules that need types (whose resolver keeps
//! answers in the order files ask, so they run on every file as in the full run) and lint's
//! project checks' facts; no other rule runs on them.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The files a run reports on: paths relative to the root, `/`-separated.
#[derive(Clone, Debug, Default)]
pub struct Targets {
    /// Files, sorted.
    files: Vec<String>,
    /// Directories whose every file is targeted, sorted; `""` is the root itself.
    dirs: Vec<String>,
}

impl Targets {
    pub fn new(mut files: Vec<String>, mut dirs: Vec<String>) -> Targets {
        files.sort();
        files.dedup();
        dirs.sort();
        dirs.dedup();
        Targets { files, dirs }
    }

    /// Whether the file (or folder) at `rel` is targeted.
    pub fn contains(&self, rel: &str) -> bool {
        self.files.binary_search_by(|f| f.as_str().cmp(rel)).is_ok() || self.dirs.iter().any(|d| d.is_empty() || rel == d || (rel.len() > d.len() && rel.starts_with(d.as_str()) && rel.as_bytes()[d.len()] == b'/'))
    }

    /// Whether the directory at `rel` may hold a targeted file.
    pub fn may_hold(&self, rel: &str) -> bool {
        let under = |p: &str| p.len() > rel.len() && p.starts_with(rel) && p.as_bytes()[rel.len()] == b'/';
        self.contains(rel) || self.files.iter().any(|f| under(f)) || self.dirs.iter().any(|d| under(d))
    }

    /// Whether every file of the project is targeted (the root is among the directories).
    pub fn everything(&self) -> bool {
        self.dirs.iter().any(|d| d.is_empty())
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.dirs.is_empty()
    }

    pub fn files(&self) -> &[String] {
        &self.files
    }

    pub fn dirs(&self) -> &[String] {
        &self.dirs
    }

    /// The targets that `other` targets too.
    pub fn intersect(&self, other: &Targets) -> Targets {
        let files = self.files.iter().filter(|f| other.contains(f)).chain(other.files.iter().filter(|f| self.contains(f))).cloned().collect();
        let dirs = self.dirs.iter().filter(|d| other.contains(d)).chain(other.dirs.iter().filter(|d| self.contains(d))).cloned().collect();
        Targets::new(files, dirs)
    }
}

/// Where a targeted run's files come from, besides the paths on the command line.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    /// `--changed-since REF`.
    pub changed_since: Option<String>,
    /// `--staged`: the index's changes (against HEAD, or `--changed-since REF`).
    pub staged: bool,
    /// `--files-from FILE` (`-` for standard input).
    pub files_from: Option<String>,
    /// `--no-untracked`: git's untracked files are not targets (and the working tree is not
    /// walked for them).
    pub no_untracked: bool,
}

impl Sources {
    pub fn any(&self) -> bool {
        self.changed_since.is_some() || self.staged || self.files_from.is_some()
    }
}

/// The nearest directory at or above `start` that has `greenlight.toml` (or the older
/// `dittomark.toml`), `settings.gradle.kts`,
/// `settings.gradle` or `.git` (a directory, or the file of a worktree), if any.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    const MARKERS: &[&str] = &["greenlight.toml", "dittomark.toml", "settings.gradle.kts", "settings.gradle", ".git"];
    let mut dir = Some(start);
    while let Some(d) = dir {
        if MARKERS.iter().any(|m| d.join(m).exists()) {
            return Some(d.to_path_buf());
        }
        dir = d.parent();
    }
    None
}

/// The deepest directory that holds every one of `paths` (absolute, canonical); a file stands
/// for its directory.
pub fn common_dir(paths: &[PathBuf]) -> Option<PathBuf> {
    let mut common: Option<PathBuf> = None;
    for p in paths {
        let dir = if p.is_dir() { p.clone() } else { p.parent()?.to_path_buf() };
        common = Some(match common {
            None => dir,
            Some(c) => {
                let mut out = PathBuf::new();
                for (a, b) in c.components().zip(dir.components()) {
                    if a != b {
                        break;
                    }
                    out.push(a);
                }
                out
            }
        });
    }
    common
}

/// `path` relative to `root` (both canonical), `/`-separated; `None` if it is not under it.
pub fn rel_to(root: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    Some(parts.join("/"))
}

/// Run git in `dir`; its standard output, or the error to stop on.
fn git(dir: &Path, args: &[&str], what: &str) -> Result<Vec<u8>, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("{what}: cannot run git: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.lines().find(|l| !l.trim().is_empty()).unwrap_or("git failed").trim().to_string();
        return Err(format!("{what}: {err}"));
    }
    Ok(out.stdout)
}

fn nul_paths(bytes: &[u8]) -> impl Iterator<Item = String> + '_ {
    bytes.split(|&b| b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).into_owned())
}

/// The files git says changed, as absolute paths: with `changed_since`, those that differ from
/// that commit (`git diff --name-only --diff-filter=ACMR REF`, the working tree's or with
/// `staged` the index's) plus, unless `staged`, the untracked files `.gitignore` does not ignore;
/// with only `staged`, those the index changes against HEAD. Deleted files are never listed, nor
/// those outside `dir` (git is asked about `dir` only: in a monorepo the rest of the repository is
/// not walked), nor with `no_untracked` the untracked ones.
pub fn git_changed(dir: &Path, changed_since: Option<&str>, staged: bool, no_untracked: bool) -> Result<Vec<PathBuf>, String> {
    let what = match changed_since {
        Some(_) => "--changed-since",
        None => "--staged",
    };
    if let Some(r) = changed_since {
        if r.is_empty() || r.starts_with('-') {
            return Err(format!("--changed-since: `{r}` is not a commit"));
        }
    }
    // The walk of the working tree for untracked files, the longest of git's work, begins at
    // once, of `dir` only (the pathspec `.`); `--full-name` makes its paths top-relative.
    let untracked = (!staged && !no_untracked).then(|| {
        std::thread::spawn({
            let dir = dir.to_path_buf();
            move || git(&dir, &["ls-files", "--others", "--exclude-standard", "--full-name", "-z", "--", "."], what)
        })
    });
    // The repository's top and, in the same call, whether REF is a commit.
    let spec = changed_since.map(|r| format!("{r}^{{commit}}"));
    let mut rev = vec!["rev-parse", "--show-toplevel"];
    if let Some(spec) = &spec {
        rev.extend(["--verify", "--quiet", spec.as_str()]);
    }
    let out = Command::new("git").arg("-C").arg(dir).args(&rev).output().map_err(|e| format!("{what}: cannot run git: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Some(top) = stdout.lines().next().map(|l| l.trim_end_matches('\r')).filter(|l| !l.is_empty()) else {
        return Err(format!("{what}: {} is not in a git repository", dir.display()));
    };
    let top = PathBuf::from(top);
    if !out.status.success() {
        return Err(format!("--changed-since: `{}` is not a commit in {}", changed_since.unwrap_or("HEAD"), top.display()));
    }
    let mut args = vec!["--no-literal-pathspecs", "diff", "--name-only", "-z", "--diff-filter=ACMR", "--no-ext-diff"];
    if staged {
        args.push("--cached");
    }
    if let Some(r) = changed_since {
        args.push(r);
    }
    args.push("--");
    // `dir`, as a pathspec from the top (where the paths git prints start): the whole
    // repository when it is the top.
    let within = crate::paths::canonical(&top).ok().and_then(|t| crate::paths::canonical(dir).ok().and_then(|d| d.strip_prefix(&t).ok().map(|r| r.to_string_lossy().replace('\\', "/"))));
    let within = within.filter(|r| !r.is_empty()).map(|r| format!(":(top,literal){r}"));
    if let Some(w) = &within {
        args.push(w.as_str());
    }
    let mut files: Vec<PathBuf> = nul_paths(&git(&top, &args, what)?).map(|p| top.join(p)).collect();
    if let Some(h) = untracked {
        let out = h.join().map_err(|_| format!("{what}: git ls-files failed"))??;
        files.extend(nul_paths(&out).map(|p| top.join(p)));
    }
    Ok(files)
}

/// The paths `--files-from` lists, one a line (blank lines skipped), relative to the current
/// directory; `-` reads them from standard input.
pub fn read_files_from(src: &str) -> Result<Vec<PathBuf>, String> {
    let text = if src == "-" {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).map_err(|e| format!("--files-from -: {e}"))?;
        s
    } else {
        std::fs::read_to_string(src).map_err(|e| format!("--files-from {src}: {e}"))?
    };
    Ok(text.lines().map(|l| l.trim_end_matches('\r')).filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect())
}

/// What a `check` or `fix` is about: its root, and the files it reports on (`None`: all).
#[derive(Debug)]
pub struct Scope {
    pub root: PathBuf,
    pub targets: Option<Targets>,
}

/// Work out the root and the targets from the command line.
///
/// * `--root DIR`: the root; every path given is a target.
/// * No path and no other source: the current directory is the root, the whole project checked.
/// * One path, a directory, and no `--root`: that directory is the root (`check [ROOT]`), and the
///   whole project is checked, unless `--files-from` / `--changed-since` / `--staged` name files.
/// * Otherwise the paths are targets, and the root is the nearest directory above them all (above
///   the current directory, with no path) holding `greenlight.toml`, `settings.gradle(.kts)` or
///   `.git`; failing that, the deepest directory holding them all.
///
/// Paths given must exist and be under the root. Files from `--files-from` or git that do not
/// exist (deleted) or are outside the root (another project of a monorepo) are left out. With both
/// paths and another source, the targets are the source's files under those paths.
pub fn resolve(explicit_root: Option<&Path>, paths: &[String], sources: &Sources) -> Result<Scope, String> {
    let canon = |p: &Path| crate::paths::canonical(p).map_err(|e| format!("{}: {e}", p.display()));
    let given: Vec<PathBuf> = paths.iter().map(|p| canon(Path::new(p))).collect::<Result<_, _>>()?;
    let legacy_root = explicit_root.is_none() && given.len() == 1 && given[0].is_dir();
    let root = match explicit_root {
        Some(r) => canon(r)?,
        None if legacy_root => given[0].clone(),
        None if given.is_empty() && !sources.any() => canon(Path::new("."))?,
        None => {
            let start = if given.is_empty() { canon(Path::new("."))? } else { common_dir(&given).ok_or("no directory holds every path given")? };
            find_root(&start).unwrap_or(start)
        }
    };
    if !root.is_dir() {
        return Err(format!("{}: the root must be a directory", root.display()));
    }
    // The paths given, as targets.
    let from_paths = if legacy_root || given.is_empty() {
        None
    } else {
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        for (p, shown) in given.iter().zip(paths) {
            let rel = rel_to(&root, p).ok_or_else(|| format!("{shown} is not under the root {}", root.display()))?;
            if p.is_dir() {
                dirs.push(rel);
            } else {
                files.push(rel);
            }
        }
        Some(Targets::new(files, dirs))
    };
    if sources.no_untracked && sources.changed_since.is_none() && !sources.staged {
        return Err("--no-untracked goes with --changed-since".into());
    }
    if !sources.any() {
        return Ok(Scope { root, targets: from_paths });
    }
    let mut listed: Vec<PathBuf> = Vec::new();
    if sources.changed_since.is_some() || sources.staged {
        listed.extend(git_changed(&root, sources.changed_since.as_deref(), sources.staged, sources.no_untracked)?);
    }
    if let Some(src) = &sources.files_from {
        listed.extend(read_files_from(src)?);
    }
    let files: Vec<String> = listed.iter().filter_map(|p| crate::paths::canonical(p).ok()).filter(|p| p.is_file()).filter_map(|p| rel_to(&root, &p)).collect();
    let mut targets = Targets::new(files, Vec::new());
    if let Some(within) = &from_paths {
        targets = targets.intersect(within);
    }
    Ok(Scope { root, targets: Some(targets) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_files_and_directories() {
        let t = Targets::new(vec!["app/src/A.kt".into()], vec!["lib".into()]);
        assert!(t.contains("app/src/A.kt"));
        assert!(!t.contains("app/src/B.kt"));
        assert!(t.contains("lib/src/C.kt"));
        assert!(t.contains("lib"));
        assert!(!t.contains("library/C.kt"));
        assert!(!t.everything());
        assert!(Targets::new(vec![], vec!["".into()]).contains("x/y.kt"));
    }

    #[test]
    fn intersect_keeps_the_files_under_the_paths() {
        let changed = Targets::new(vec!["app/A.kt".into(), "lib/B.kt".into(), "C.kt".into()], vec![]);
        let within = Targets::new(vec!["C.kt".into()], vec!["lib".into()]);
        let both = changed.intersect(&within);
        assert_eq!(both.files(), ["C.kt", "lib/B.kt"]);
        assert!(both.dirs().is_empty());
    }

    #[test]
    fn common_dir_of_files() {
        let d = crate::paths::canonical(&std::env::temp_dir()).unwrap().join(format!("greenlight-targets-{}", std::process::id()));
        std::fs::create_dir_all(d.join("a/b")).unwrap();
        std::fs::create_dir_all(d.join("a/c")).unwrap();
        std::fs::write(d.join("a/b/X.kt"), "").unwrap();
        std::fs::write(d.join("a/c/Y.kt"), "").unwrap();
        assert_eq!(common_dir(&[d.join("a/b/X.kt"), d.join("a/c/Y.kt")]), Some(d.join("a")));
        assert_eq!(common_dir(&[d.join("a/b/X.kt")]), Some(d.join("a/b")));
        std::fs::write(d.join("settings.gradle.kts"), "").unwrap();
        assert_eq!(find_root(&d.join("a/b")), Some(d.clone()));
        let _ = std::fs::remove_dir_all(&d);
    }
}
