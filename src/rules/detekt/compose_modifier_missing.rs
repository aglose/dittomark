//! compose-rules' `ModifierMissing` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Options read (rules/common/.../ModifierMissing.kt and the detekt wrapper): `customModifiers`,
//! `contentEmitters`, `contentEmittersDenylist`, `modifierMissingIgnoreAnnotated`,
//! `checkModifiersForVisibility` (`only_public`), and `ignoreAnnotated`, which the wrapper also
//! checks itself against the function's own annotations.

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierMissing",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(PartialEq)]
enum Visibility {
    OnlyPublic,
    PublicAndInternal,
    All,
}

pub struct Rule {
    types: Vec<String>,
    emitters: cx::Emitters,
    ignore_annotated: Vec<String>,
    missing_ignore_annotated: Vec<String>,
    visibility: Visibility,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            types: Vec::new(),
            emitters: cx::Emitters::default(),
            ignore_annotated: Vec::new(),
            missing_ignore_annotated: Vec::new(),
            visibility: Visibility::OnlyPublic,
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "This @Composable function emits content but doesn't have a modifier parameter.\nSee https://mrmans0n.github.io/compose-rules/rules/#when-should-i-expose-modifier-parameters for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
        self.emitters = cx::Emitters::from_cfg(cfg);
        self.ignore_annotated = cfg.list("ignoreAnnotated", &[]).iter().map(|s| s.trim().to_string()).collect();
        self.missing_ignore_annotated = cx::compose_list(cfg, "modifierMissingIgnoreAnnotated");
        // Any other value behaves as `only_public`.
        self.visibility = match cfg.str("checkModifiersForVisibility", "only_public").as_str() {
            "public_and_internal" => Visibility::PublicAndInternal,
            "all" => Visibility::All,
            _ => Visibility::OnlyPublic,
        };
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        if cx::is_annotated_with(f, n, &self.ignore_annotated) {
            return;
        }
        // returnsValue: a declared return type other than `Unit`.
        let returns_value = f.tree.k(n) == K::Fun && return_type(f, n).map_or(false, |t| f.text(t) != b"Unit");
        if returns_value
            || f.has_modifier(n, Soft::Override)
            || cx::defined_in_interface(f, n)
            || cx::is_preview(f, n)
            || cx::is_modifier_receiver(f, n, &self.types)
        {
            return;
        }
        if cx::is_annotated_with(f, n, &self.missing_ignore_annotated) {
            return;
        }
        // psiUtil's `isPublic` (a local function is never public); compose-rules' `isInternal`:
        // the visibility keyword is `internal`.
        let is_public = cx::is_public(f, n);
        let check = match self.visibility {
            Visibility::OnlyPublic => is_public,
            Visibility::PublicAndInternal => is_public || cx::visibility(f, n) == Some(Soft::Internal),
            Visibility::All => true,
        };
        if !check || cx::modifier_parameter(f, n, &self.types).is_some() {
            return;
        }
        if self.emitters.function_emits(f, n) {
            out.name(f, n, MSG);
        }
    }
}
