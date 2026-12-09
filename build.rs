//! Stamps the binary with what `greenlight --version` prints: the commit it was built from and the
//! target it was built for. No dependencies: it asks `git` itself, and a build from a source
//! tarball (no `.git`, or no `git` on the PATH) prints `unknown` for the commit instead of failing.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=GREENLIGHT_BUILD_TARGET={target}");
    println!("cargo:rerun-if-env-changed=GREENLIGHT_GIT_SHA");

    // A packager may state the commit (a tarball has no `.git` to ask).
    let sha = std::env::var("GREENLIGHT_GIT_SHA").ok().filter(|s| !s.trim().is_empty()).or_else(git_sha).unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=GREENLIGHT_GIT_SHA={}", sha.trim());

    // Rebuild only when the commit can have changed: HEAD moved to another branch or commit, or
    // the branch it points at moved. Without these lines Cargo would rerun this script whenever
    // any file of the package changed; with them, and no `.git`, it never reruns it.
    println!("cargo:rerun-if-changed=build.rs");
    if let Some(git_dir) = git_dir() {
        let head = git_dir.join("HEAD");
        println!("cargo:rerun-if-changed={}", head.display());
        if let Ok(text) = std::fs::read_to_string(&head) {
            if let Some(r) = text.trim().strip_prefix("ref: ") {
                // In a worktree the branch refs live in the main repository's directory.
                let common = common_dir(&git_dir);
                for dir in [&git_dir, &common] {
                    let p = dir.join(r);
                    if p.exists() {
                        println!("cargo:rerun-if-changed={}", p.display());
                    }
                }
                // A packed ref moves when `git pack-refs` runs, or a fetch rewrites it.
                let packed = common.join("packed-refs");
                if packed.exists() {
                    println!("cargo:rerun-if-changed={}", packed.display());
                }
            }
        }
    }
}

fn git_sha() -> Option<String> {
    git_dir()?;
    let out = Command::new("git").args(["rev-parse", "--short=9", "HEAD"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8(out.stdout).ok()?.trim().to_string();
    if sha.is_empty() {
        return None;
    }
    // (No `-dirty` mark: the script does not rerun on every edit, so it would go stale.)
    Some(sha)
}

/// The `.git` directory of the checkout the package is in: `.git` itself, or the directory a
/// worktree's `.git` file points at. `None` outside a git checkout.
fn git_dir() -> Option<PathBuf> {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR")?);
    let mut dir: &Path = &manifest;
    loop {
        let dotgit = dir.join(".git");
        if dotgit.is_dir() {
            return Some(dotgit);
        }
        if dotgit.is_file() {
            let text = std::fs::read_to_string(&dotgit).ok()?;
            let target = text.trim().strip_prefix("gitdir:")?.trim();
            let p = Path::new(target);
            return Some(if p.is_absolute() { p.to_path_buf() } else { dir.join(p) });
        }
        dir = dir.parent()?;
    }
}

/// Where the refs shared by every worktree live (`commondir`), or the git directory itself.
fn common_dir(git_dir: &Path) -> PathBuf {
    match std::fs::read_to_string(git_dir.join("commondir")) {
        Ok(text) => {
            let p = Path::new(text.trim());
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                git_dir.join(p)
            }
        }
        Err(_) => git_dir.to_path_buf(),
    }
}
