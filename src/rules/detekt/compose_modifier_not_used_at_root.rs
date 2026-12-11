//! compose-rules' `ModifierNotUsedAtRoot` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_common as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierNotUsedAtRoot",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    types: Vec<String>,
    emitters: cx::Emitters,
    /// The compose-rules release followed (`[detekt] compose-rules-version`): see `ModifierEra`.
    era: cx::ModifierEra,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { types: Vec::new(), emitters: cx::Emitters::default(), era: cx::ModifierEra::Latest };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "The main Modifier of a @Composable should be applied once as a first modifier in the chain to the root-most layout in the component implementation.\nYou should move the modifier usage to the appropriate parent Composable.\nSee https://mrmans0n.github.io/compose-rules/rules/#modifiers-should-be-used-at-the-top-most-layout-of-the-component for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
        self.emitters = cx::Emitters::from_config(cfg);
        self.era = cx::ModifierEra::of(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        // Only the main modifier: the parameter `modifierParameter` picks must be `modifier`.
        let Some(modifier) = cx::modifier_parameter(f, n, &self.types) else { return };
        if f.name(modifier) != Some(b"modifier") {
            return;
        }
        let Some(code) = body_block(f, n) else { return };
        let era = self.era;
        let modifiers = cx::obtain_all_modifier_names_in(f, code, b"modifier", era);
        for c in f.tree.descendants(code) {
            if f.tree.k(c) != K::Call || !cx::callee_starts_upper(f, c) {
                continue;
            }
            let args = cx::arguments_using_modifiers_in(f, c, &modifiers, &self.types, era);
            if args.is_empty() {
                continue;
            }
            // Up to 0.6.2: the first argument using a modifier, shadowed or not, and no call is
            // dropped for shadowing (`ModifierEra`).
            let legacy = era == cx::ModifierEra::V062;
            // The modifier names that a function or lambda between the call and the composable
            // takes as parameters.
            let mut shadowed: Vec<&[u8]> = Vec::new();
            let mut p = f.tree.parent_of(c);
            while let Some(a) = p {
                if a == n {
                    break;
                }
                if cx::is_function_kind(f.tree.k(a)) {
                    for vp in value_params(f, a) {
                        for name in cx::param_names(f, vp) {
                            if modifiers.contains(&name) {
                                shadowed.push(name);
                            }
                        }
                    }
                }
                p = f.tree.parent_of(a);
            }
            let usage = args
                .iter()
                .copied()
                .find(|&arg| {
                    let Some(e) = cx::arg_expr(f, arg) else { return true };
                    // The 0.6.3 to 0.6.7 releases look at the argument as written.
                    let e = if era == cx::ModifierEra::Latest { deparenthesize(f, e) } else { e };
                    match f.tree.k(e) {
                        k if cx::is_reference(k) => !shadowed.contains(&f.text(e)),
                        K::DotQualified => !shadowed.contains(&f.text(cx::root_expression(f, e))),
                        _ => true,
                    }
                })
                .filter(|_| !legacy)
                .unwrap_or(args[0]);
            if !legacy && cx::is_fully_shadowed(f, c, &modifiers, n, &self.types, era) {
                continue;
            }
            // A call above it (below the body) that emits content, before any denylisted one.
            let mut emits_above = false;
            let mut p = f.tree.parent_of(c);
            while let Some(a) = p {
                if a == code {
                    break;
                }
                if f.tree.k(a) == K::Call {
                    if self.emitters.is_denylisted(f, a) {
                        break;
                    }
                    if self.emitters.call_emits_content(f, a) {
                        emits_above = true;
                        break;
                    }
                }
                p = f.tree.parent_of(a);
            }
            if emits_above {
                out.node(f, usage, MSG);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;

    fn run(src: &str) -> Vec<(u32, u32)> {
        let dir = std::env::temp_dir().join(format!("dm-compose-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Test.kt"), src).unwrap();
        let mut cfg = Config::new(dir.clone());
        cfg.lint_enabled = false;
        cfg.only = vec!["ModifierNotUsedAtRoot".into()];
        cfg.detekt = crate::yaml::parse("Compose:\n  active: true\n");
        let run = Engine::new(cfg).run();
        let _ = std::fs::remove_dir_all(&dir);
        run.findings.into_iter().map(|f| (f.line, f.col)).collect()
    }

    #[test]
    fn modifier_then_at_root_and_partial_shadowing() {
        let ok = run(
            r#"@Composable
fun AtRootWithThen(modifier: Modifier = Modifier) {
    Row(modifier = Modifier.then(modifier)) {
        Text("ok")
    }
}

@Composable
fun LambdaParamShadowsModifier(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Scaffold { modifier ->
            val innerAlias = modifier.padding(4.dp)
            Text("inner", modifier = innerAlias)
        }
    }
}
"#,
        );
        assert!(ok.is_empty(), "expected no findings, got {ok:?}");

        let bad = run(
            r#"@Composable
fun NestedWithThenAndPartialShadow(modifier: Modifier = Modifier) {
    val alias = modifier.padding(2.dp)
    Column {
        Scaffold { modifier ->
            Row(modifier = modifier, otherModifier = Modifier.then(alias)) {
                Text("inner")
            }
        }
    }
}
"#,
        );
        assert_eq!(bad.len(), 1, "expected 1 finding on outer unshadowed alias arg, got {bad:?}");
        assert_eq!(bad[0], (6, 38));
    }
}
