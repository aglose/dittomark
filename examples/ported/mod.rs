//! Three in-house rules ported to dittomark's Detector- and Rule-shaped API (`dittomark::api`),
//! one of each kind: a Kotlin call (`design_system`), a class and its annotations
//! (`no_init_with_inject`), an XML attribute (`semantic_colors`). Each file starts with the
//! original Kotlin; `docs/CUSTOM-RULES.md` (section 5) sets them side by side.
//!
//! The same three run in a `dittomark` of their own (`examples/ported_dittomark.rs`) and in the
//! example plugin (`examples/example_plugin.rs`); `tests/ported_rules.rs` and `tests/plugin.rs`
//! run them on `tests/fixtures/ported`.

pub mod design_system;
pub mod no_init_with_inject;
pub mod semantic_colors;

use dittomark::api::{detekt, lint};
use dittomark::rules::Registry;

/// Add the three to a registry.
pub fn register(registry: &mut Registry) {
    registry.checks.push(lint::detector(design_system::DesignSystemDetector));
    registry.kt.push(detekt::rule(no_init_with_inject::NoInitBlockWithInject::default()));
    registry.checks.push(lint::detector(semantic_colors::SemanticColorDetector));
}
