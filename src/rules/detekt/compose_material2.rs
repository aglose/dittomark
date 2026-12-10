//! compose-rules' `Material2` (io.nlopez.compose.rules, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules (rules/common/src/main/kotlin/io/nlopez/compose/rules/Material2.kt,
//! rules/detekt/src/main/kotlin/io/nlopez/compose/rules/detekt/Material2Check.kt).
//! Configured under `Compose:` in a detekt configuration. Default options (config/config.yml):
//!   active: false
//!   allowedFromM2: []

use super::compose_common as cx;
use crate::rules::ktlint::imports::import_path;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "Material2",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const M2_FQ: &str = "androidx.compose.material";
const NOT_IN_M2: &[&str] = &["androidx.compose.material.icons"];

const MSG: &str = "Compose Material 2 is disallowed by your configuration.\nSee https://mrmans0n.github.io/compose-rules/rules/#dont-use-material-2 for more information.";

pub struct Rule {
    allowed_fq_names: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_fq_names: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Segment-boundary prefix match matching Kotlin's `FqName.startsWith(FqName)`.
fn fq_starts_with(fq: &str, prefix: &str) -> bool {
    fq == prefix || fq.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('.'))
}

/// Whether `s` would be accepted by `org.jetbrains.kotlin.name.FqName(s)`.
fn is_valid_fq_name(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|seg| {
            !seg.is_empty()
                && !seg.bytes().any(|b| {
                    b.is_ascii_whitespace()
                        || matches!(
                            b,
                            b'(' | b')' | b'{' | b'}' | b'[' | b']' | b'<' | b'>' | b'"' | b'\''
                                | b',' | b';' | b'/' | b'\\' | b'=' | b'?' | b'!' | b':'
                        )
                })
        })
}

impl Rule {
    fn is_disallowed(&self, fq: &str) -> bool {
        fq_starts_with(fq, M2_FQ) && !self.allowed_fq_names.iter().any(|a| fq_starts_with(fq, a))
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_fq_names = NOT_IN_M2.iter().map(|&s| s.to_string()).collect();
        for entry in cx::cfg_set(cfg, "allowedFromM2") {
            let trimmed = entry.trim().trim_start_matches('.');
            if !trimmed.is_empty() {
                self.allowed_fq_names.push(format!("{M2_FQ}.{trimmed}"));
            }
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective, K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::ImportDirective => {
                let Some(ip) = import_path(f, n) else { return };
                let fq = ip.segments.join(".");
                if self.is_disallowed(&fq) {
                    out.node(f, n, MSG);
                }
            }
            K::DotQualified => {
                // Ignore dot-qualified expressions inside import lists and package headers.
                if f.tree.ancestor(n, &[K::ImportList, K::PackageDirective]).is_some() {
                    return;
                }
                // `dedupUsingOutermost()`: only evaluate the outermost dot-qualified chain.
                if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::DotQualified) {
                    return;
                }
                let mut kids = f.tree.children(n);
                let (Some(recv), Some(sel)) = (kids.next(), kids.next()) else { return };
                match f.tree.k(sel) {
                    K::Call => {
                        let Some(callee) = f.tree.first_child(sel).filter(|&c| f.tree.k(c) == K::NameRef) else {
                            return;
                        };
                        let fq = format!("{}.{}", f.text_str(recv), f.text_str(callee));
                        if is_valid_fq_name(&fq) && self.is_disallowed(&fq) {
                            out.node(f, n, MSG);
                        }
                    }
                    K::NameRef => {
                        let fq = f.text_str(n);
                        if is_valid_fq_name(fq) && self.is_disallowed(fq) {
                            out.node(f, n, MSG);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;

    fn run(src: &str, yml: &str) -> Vec<(u32, u32, String)> {
        let dir = std::env::temp_dir().join(format!(
            "greenlight-material2-{}-{}",
            std::process::id(),
            src.len()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg_path = dir.join("detekt.yml");
        std::fs::write(&cfg_path, yml).unwrap();
        std::fs::write(dir.join("Sample.kt"), src).unwrap();
        let mut cfg = Config::new(dir.clone());
        cfg.lint_enabled = false;
        cfg.ktlint_enabled = false;
        cfg.detekt_defaults = false;
        cfg.load_detekt_configs(&[cfg_path]).unwrap();
        let run = Engine::new(cfg).run();
        let out = run.findings.iter().map(|f| (f.line, f.col, f.msg.clone())).collect();
        let _ = std::fs::remove_dir_all(&dir);
        out
    }

    #[test]
    fn reports_disallowed_m2_imports_and_respects_allowlist() {
        let yml = "Compose:\n  Material2:\n    active: true\n    allowedFromM2: ['TopAppBar', 'ripple.RippleAlpha']\n";
        let src = "\
import androidx.compose.material.Surface
import androidx.compose.material.Text
import androidx.compose.material.Typography as M2Typography
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.Icons.Arrow
import androidx.compose.material.TopAppBar
import androidx.compose.material.ripple.RippleAlpha
import androidx.compose.material.ripple.rememberRipple
import androidx.compose.material3.Text as M3Text
";
        let got = run(src, yml);
        let locs: Vec<(u32, u32)> = got.iter().map(|(l, c, _)| (*l, *c)).collect();
        assert_eq!(locs, vec![(1, 1), (2, 1), (3, 1), (8, 1)]);
        for (_, _, msg) in &got {
            assert_eq!(msg, super::MSG);
        }
    }

    #[test]
    fn reports_disallowed_m2_dot_qualified_and_dedups_outermost() {
        let yml = "Compose:\n  Material2:\n    active: true\n    allowedFromM2:\n      - TopAppBar\n";
        let src = "\
@Composable
fun Something() {
    androidx.compose.material.Text(\"hi\")
    Icon(imageVector = androidx.compose.material.potato.Banana, contentDescription = null)
    androidx.compose.material.TopAppBar(title = { Text(\"boo\") })
    Icon(imageVector = androidx.compose.material.icons.Icons.Arrow, contentDescription = null)
    androidx.compose.material3.Text(\"ok\")
}
";
        let got = run(src, yml);
        let locs: Vec<(u32, u32)> = got.iter().map(|(l, c, _)| (*l, *c)).collect();
        assert_eq!(locs, vec![(3, 5), (4, 24)]);
    }
}
