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

#[cfg(test)]
mod tests {
    use super::glob_match as g;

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
