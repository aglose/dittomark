//! Every rule of the original tools that dittomark has no port for at all (not even a stub), with
//! the reason: generated from the tools' own inventories (detekt 2.0.0-alpha.7, lint 9.6). These
//! are the deep tier: run the original tool for them and import its report (`[import]`).

use crate::rules::Origin;

/// (origin, rule set or category, id, on by default, why dittomark does not run it).
pub static NOT_PORTED: &[(Origin, &str, &str, bool, &str)] = &[
    (Origin::Detekt, "coroutines", "CoroutineLaunchedInTestWithoutRunTest", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "MissingStackTraceRecoverable", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunInFinallySection", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunSwallowedCancellation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunWithCoroutineScopeReceiver", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "performance", "UnnecessarySubjectlessWhen", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "CastNullableToNonNullableType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "CastToNullableType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "Deprecation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "ElseCaseInsteadOfExhaustiveWhen", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "ExitOutsideMain", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "IgnoredJavaDefaultMethod", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "NullCheckOnMutableProperty", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "NullableToStringCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "PropertyUsedBeforeDeclaration", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "UnnecessaryNotNullCheck", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "UnsafeCast", true, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "CouldBeSequence", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "DontDowncastCollectionTypes", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "NestedScopeFunctions", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "ReplaceSafeCallChainWithRun", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryAny", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryLet", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryReversed", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UseIfEmptyOrIfBlank", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UseSumOfInsteadOfFlatMapSize", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "AvoidDollarLiteralInterpolation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "CanBeNonNullable", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "CollapseAnnotationUseSiteTargets", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "DoubleNegativeExpression", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenAnnotation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenMethodCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenNamedParam", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenOptIn", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenSuperclass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "MaxChainedCallsOnSameLine", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "NullableBooleanCheck", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "OptionalUnit", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "RedundantExplicitType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryChainedSafeCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryCompanionObjectAccess", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryFullyQualifiedName", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryInnerClass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UseDataClass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Lint, "Accessibility", "AccessibilityScrollActions", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Aligned16KB", true, "needs bytecode or binary files"),
    (Origin::Lint, "Correctness", "AppCompatMethod", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ApplySharedPref", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "BrokenIterator", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "CommitPrefEdits", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "CommitTransaction", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DefaultEncoding", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DeprecatedSinceApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DiffUtilEquals", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DiscouragedApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "FileEndsWithExt", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "GuardedBy", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "HalfFloat", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Immutable", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ImplicitSamInstance", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "InvalidPackage", false, "needs bytecode or binary files"),
    (Origin::Lint, "Correctness", "JobSchedulerService", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MemberExtensionConflict", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MissingExplicitUriGrant", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "NoOp", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ObjectAnimatorBinding", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "OnClick", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ReflectionAnnotation", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Registered", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "RequiresFeature", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Slices", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "StaticInitializerThreadConstraint", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ThreadConstraint", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ValidFragment", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ViewBindingType", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "WebViewApiAvailability", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "WrongThreadInterprocedural", false, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "KotlincFE10", false, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "UElementAsPsi", true, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "UastImplementation", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "AnimatorKeep", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "LaunchActivityFromNotification", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "NotificationTrampoline", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "Recycle", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "SyntheticAccessor", false, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "Wakelock", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "WakelockTimeout", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "CompileTimeConstant", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "IntentWithNullActionLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "MutableImplicitPendingIntent", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "TrulyRandom", true, "needs bytecode or binary files"),
    (Origin::Lint, "Security", "UnsafeImplicitIntentLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "UnsafeIntentLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "UnsanitizedFilenameFromContentProvider", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "VulnerableCordovaVersion", false, "needs bytecode or binary files"),
    (Origin::Lint, "Usability", "WearRecents", true, "needs resolved types or calls"),
    (Origin::Lint, "Usability:Icons", "ActivityIconColor", true, "needs resolved calls: the icon passed to OngoingActivity.Builder.setAnimatedIcon/setStaticIcon"),
];

#[cfg(test)]
mod tests {
    use super::NOT_PORTED;
    use crate::rules::{detekt, lint, Origin};
    use std::collections::HashSet;

    #[test]
    fn inventory_has_no_duplicates_or_ported_rules() {
        let mut seen = HashSet::new();
        for &(origin, _, id, _, _) in NOT_PORTED {
            assert!(seen.insert((origin, id)), "duplicate entry in inventory::NOT_PORTED: {origin:?} {id}");
        }
        let detekt_impl: HashSet<&str> = detekt::known().into_iter().filter(|(_, imp)| *imp).map(|(m, _)| m.id).collect();
        let lint_impl: HashSet<&str> = lint::known().into_iter().filter(|(_, imp)| *imp).map(|(m, _)| m.id).collect();
        let lint_unported: HashSet<&str> = lint::unported().into_iter().map(|(id, _)| id).collect();
        for &(origin, _, id, _, _) in NOT_PORTED {
            match origin {
                Origin::Detekt => assert!(!detekt_impl.contains(id), "ported detekt rule still in NOT_PORTED: {id}"),
                Origin::Lint => {
                    assert!(!lint_impl.contains(id), "ported lint check still in NOT_PORTED: {id}");
                    assert!(!lint_unported.contains(id), "lint check double-counted in NOT_PORTED and detector UNPORTED: {id}");
                }
                Origin::Custom | Origin::Ktlint => {}
            }
        }
    }
}
