//! Path globs, as detekt's `excludes` and lint's `<ignore path>` write them: `*` within a path
//! segment, `**` across segments, `?` one character, `{a,b}` alternatives. Matching is a small
//! backtracking loop over bytes with no allocation.

pub fn glob_match(pattern: &[u8], path: &[u8]) -> bool {
    if pattern.contains(&b'{') {
        // Expand the first `{a,b}` group and try each alternative.
        if let Some(open) = pattern.iter().position(|&b| b == b'{') {
            if let Some(close_rel) = pattern[open..].iter().position(|&b| b == b'}') {
                let close = open + close_rel;
                let (head, tail) = (&pattern[..open], &pattern[close + 1..]);
                for alt in pattern[open + 1..close].split(|&b| b == b',') {
                    let mut p = Vec::with_capacity(head.len() + alt.len() + tail.len());
                    p.extend_from_slice(head);
                    p.extend_from_slice(alt);
                    p.extend_from_slice(tail);
                    if glob_match(&p, path) {
                        return true;
                    }
                }
                return false;
            }
        }
    }
    matches(pattern, path)
}

fn matches(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    // Where to resume after the last `*` or `**`: (pattern index after it, string index, crosses `/`).
    let mut star: Option<(usize, usize, bool)> = None;
    let mut dstar: Option<(usize, usize)> = None;
    loop {
        if pi < p.len() {
            let c = p[pi];
            if c == b'*' {
                if pi + 1 < p.len() && p[pi + 1] == b'*' {
                    // `**/` also matches nothing at all: `**/test/**` matches `test/a`.
                    let mut next = pi + 2;
                    if next < p.len() && p[next] == b'/' {
                        next += 1;
                    }
                    dstar = Some((next, si));
                    star = None;
                    pi = next;
                    continue;
                }
                star = Some((pi + 1, si, false));
                pi += 1;
                continue;
            }
            if si < s.len() && (c == s[si] || (c == b'?' && s[si] != b'/')) {
                pi += 1;
                si += 1;
                continue;
            }
        } else if si == s.len() {
            return true;
        }
        // Mismatch: let the nearest `*` take one more byte, or failing that the nearest `**`.
        if let Some((sp, ss, _)) = star {
            if ss < s.len() && s[ss] != b'/' {
                star = Some((sp, ss + 1, false));
                pi = sp;
                si = ss + 1;
                continue;
            }
            star = None;
        }
        if let Some((dp, ds)) = dstar {
            if ds < s.len() {
                // Advance to just past the next `/`, or by one byte inside the last segment.
                let mut ns = ds + 1;
                while ns < s.len() && s[ns - 1] != b'/' {
                    ns += 1;
                }
                dstar = Some((dp, ns));
                pi = dp;
                si = ns;
                continue;
            }
        }
        return false;
    }
}

/// A list of globs, asked whether any matches a path, without trying the globs that cannot:
/// each is filed under the directory its literal start names (`app/src/` for
/// `app/src/**/gen/**`), and a path is tried only against the globs filed under one of its own
/// directories (and those with no literal directory, such as `**/build/**`). With a glob per
/// module, as a 270-module build's detekt excludes are, a file meets its own module's few rather
/// than all of them. The answer is `globs.iter().any(|g| glob_match(g, path))`'s.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GlobSet {
    globs: Vec<String>,
    /// The literal directory (up to and including its last `/`, before any `*`, `?` or `{`) →
    /// the globs that start with it. The empty directory holds those that name none.
    by_dir: std::collections::HashMap<Vec<u8>, Vec<u32>>,
}

impl GlobSet {
    pub fn new(globs: &[String]) -> GlobSet {
        let mut by_dir: std::collections::HashMap<Vec<u8>, Vec<u32>> = std::collections::HashMap::new();
        for (i, g) in globs.iter().enumerate() {
            let b = g.as_bytes();
            // Before its first wildcard a glob matches byte for byte, so a path it matches starts
            // with that literal part, and with its directory.
            let literal = &b[..b.iter().position(|c| matches!(c, b'*' | b'?' | b'{')).unwrap_or(b.len())];
            let dir = &literal[..literal.iter().rposition(|&c| c == b'/').map_or(0, |p| p + 1)];
            by_dir.entry(dir.to_vec()).or_default().push(i as u32);
        }
        GlobSet { globs: globs.to_vec(), by_dir }
    }

    pub fn is_empty(&self) -> bool {
        self.globs.is_empty()
    }

    pub fn any(&self, path: &[u8]) -> bool {
        if self.globs.is_empty() {
            return false;
        }
        let try_dir = |dir: &[u8]| self.by_dir.get(dir).is_some_and(|ids| ids.iter().any(|&i| glob_match(self.globs[i as usize].as_bytes(), path)));
        if try_dir(b"") {
            return true;
        }
        path.iter().enumerate().any(|(i, &c)| c == b'/' && try_dir(&path[..=i]))
    }
}

#[cfg(test)]
mod tests {
    use super::glob_match as g;

    #[test]
    fn a_glob_set_answers_as_trying_every_glob_would() {
        let globs: Vec<String> = [
            "app/src/main/org/rustls/platformverifier/**",
            "app/build/",
            "features/x/impl/src/**/gen/**",
            "features/*/api/**",
            "**/build/**",
            "lib/{a,b}/**",
            "lib/c?/x.kt",
            "settings.gradle.kts",
            "core/A.kt",
            "*.kts",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let set = super::GlobSet::new(&globs);
        let paths = [
            "app/src/main/org/rustls/platformverifier/A.kt",
            "app/src/main/org/rustls/B.kt",
            "app/build/",
            "app/build/x.kt",
            "features/x/impl/src/main/gen/A.kt",
            "features/x/impl/src/main/A.kt",
            "features/y/api/src/A.kt",
            "features/y/impl/src/A.kt",
            "lib/a/x.kt",
            "lib/b/y/z.kt",
            "lib/c/x.kt",
            "lib/cd/x.kt",
            "lib/c/d/x.kt",
            "settings.gradle.kts",
            "app/settings.gradle.kts",
            "core/A.kt",
            "core/AB.kt",
            "build.gradle.kts",
            "x/build.gradle.kts",
            "",
        ];
        for p in paths {
            let want = globs.iter().any(|gl| g(gl.as_bytes(), p.as_bytes()));
            assert_eq!(set.any(p.as_bytes()), want, "{p}");
        }
        assert!(set.any(b"app/build/x/y.kt") && !set.any(b"app/src/main/B.kt"));
        assert!(!super::GlobSet::new(&[]).any(b"a"));
    }

    #[test]
    fn globs() {
        assert!(g(b"**/test/**", b"app/src/test/kotlin/A.kt"));
        assert!(g(b"**/test/**", b"test/A.kt"));
        assert!(!g(b"**/test/**", b"app/src/testing/A.kt"));
        assert!(g(b"*/src/**/*.kt", b"app/src/main/kotlin/a/B.kt"));
        assert!(!g(b"*/src/**/*.kt", b"features/x/src/main/B.kt"));
        assert!(g(b"features/*/src/**/*.kt", b"features/x/src/main/B.kt"));
        assert!(g(b"**/*.kts", b"build.gradle.kts"));
        assert!(g(b"**/*Test.kt", b"a/b/FooTest.kt"));
        assert!(g(b"**/{test,androidTest}/**", b"a/androidTest/B.kt"));
        assert!(g(b"**", b"anything/at/all"));
        assert!(g(b"**/build/**", b"a/build/x/y.kt"));
        assert!(!g(b"*.kt", b"a/B.kt"));
        assert!(g(b"**/resources/**", b"m/src/main/resources/x"));
    }
}
