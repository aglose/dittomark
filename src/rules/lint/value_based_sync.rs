//! lint's `SynchronizeOnValueBasedClassDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SynchronizeOnValueBasedClassDetector.kt`.
//! Issues:
//! - SynchronizeOnValueBasedClass: Synchronizing on value-based class (kotlin-semantic)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static SYNCHRONIZE_ON_VALUE_BASED_CLASS: RuleMeta = RuleMeta {
    id: "SynchronizeOnValueBasedClass",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SYNCHRONIZE_ON_VALUE_BASED_CLASS];

pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

/// Map Kotlin primitives / primitive wrappers and JDK value-based classes to the Java FQ name
/// that Android lint reports.
fn known_value_based(fq: &str) -> Option<&'static str> {
    match fq {
        "kotlin.Boolean" | "java.lang.Boolean" => Some("java.lang.Boolean"),
        "kotlin.Byte" | "java.lang.Byte" => Some("java.lang.Byte"),
        "kotlin.Short" | "java.lang.Short" => Some("java.lang.Short"),
        "kotlin.Int" | "java.lang.Integer" => Some("java.lang.Integer"),
        "kotlin.Long" | "java.lang.Long" => Some("java.lang.Long"),
        "kotlin.Float" | "java.lang.Float" => Some("java.lang.Float"),
        "kotlin.Double" | "java.lang.Double" => Some("java.lang.Double"),
        "kotlin.Char" | "java.lang.Character" => Some("java.lang.Character"),
        "java.util.Optional" => Some("java.util.Optional"),
        "java.util.OptionalInt" => Some("java.util.OptionalInt"),
        "java.util.OptionalLong" => Some("java.util.OptionalLong"),
        "java.util.OptionalDouble" => Some("java.util.OptionalDouble"),
        "java.time.Duration" => Some("java.time.Duration"),
        "java.time.Instant" => Some("java.time.Instant"),
        "java.time.LocalDate" => Some("java.time.LocalDate"),
        "java.time.LocalDateTime" => Some("java.time.LocalDateTime"),
        "java.time.LocalTime" => Some("java.time.LocalTime"),
        "java.time.MonthDay" => Some("java.time.MonthDay"),
        "java.time.OffsetDateTime" => Some("java.time.OffsetDateTime"),
        "java.time.OffsetTime" => Some("java.time.OffsetTime"),
        "java.time.Period" => Some("java.time.Period"),
        "java.time.Year" => Some("java.time.Year"),
        "java.time.YearMonth" => Some("java.time.YearMonth"),
        "java.time.ZonedDateTime" => Some("java.time.ZonedDateTime"),
        "java.time.ZoneOffset" => Some("java.time.ZoneOffset"),
        "java.time.chrono.HijrahDate" => Some("java.time.chrono.HijrahDate"),
        "java.time.chrono.JapaneseDate" => Some("java.time.chrono.JapaneseDate"),
        "java.time.chrono.MinguoDate" => Some("java.time.chrono.MinguoDate"),
        "java.time.chrono.ThaiBuddhistDate" => Some("java.time.chrono.ThaiBuddhistDate"),
        "java.lang.Runtime.Version" => Some("java.lang.Runtime.Version"),
        "java.lang.ProcessHandle" => Some("java.lang.ProcessHandle"),
        _ => None,
    }
}

/// Whether `fq` is a Kotlin `@JvmInline value class` declared in the current file or project,
/// or a library class annotated with `@jdk.internal.ValueBased` / `@kotlin.jvm.JvmInline`.
fn is_value_or_inline_class(cx: &mut Typed, fq: &str) -> bool {
    // Check library classes via classpath annotations.
    if let Some(c) = cx.sem.w.cp.class(fq) {
        if c.flags & crate::classpath::class_flags::VALUE != 0 {
            return true;
        }
    }
    // Check same-file Kotlin `value class` / `@JvmInline`.
    let f = cx.f;
    for fs in &cx.sem.w.files {
        for d in &fs.decls {
            if &*d.fq == fq && fs.file == cx.sem.fs.file {
                if f.has_modifier(d.node, Soft::Value) {
                    return true;
                }
                for ann in f.annotations(d.node) {
                    if let Ok(n) = std::str::from_utf8(f.annotation_name(ann)) {
                        if matches!(n.rsplit('.').next().unwrap_or(n), "JvmInline") {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        if f.text_str(callee_node).trim_matches('`') != "synchronized" {
            return;
        }
        let Some(args) = tree.child(call, K::ValueArgumentList) else { return };
        let Some(first_arg) = tree.children(args).find(|&c| tree.k(c) == K::ValueArgument) else { return };
        let Some(arg_expr) = tree.children(first_arg).filter(|&c| tree.k(c) != K::ValueArgumentName).last() else { return };
        let t = cx.sem.type_of(arg_expr);
        let Some(fq) = ty::fq_of(&t) else { return };
        let fq_owned = fq.to_string();
        let reported_fq: &str = if let Some(mapped) = known_value_based(&fq_owned) {
            mapped
        } else if is_value_or_inline_class(cx, &fq_owned) {
            &fq_owned
        } else {
            return;
        };
        let msg = format!(
            "Synchronizing on an instance of value-based class `{reported_fq}` is unsafe and can throw an exception when targeting API 38+"
        );
        out.report(&SYNCHRONIZE_ON_VALUE_BASED_CLASS, arg_expr, f.span(arg_expr).0, msg);
    }
}
