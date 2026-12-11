# Admission partition of the custom-rule corpus (gate G2, WP08)

Every concrete rule in the corpus of `CORPUS-INVENTORY.md` (`~/scratch/detekt-custom-corpus`,
46 repositories; the module directories are the 4th tab-separated field of each `SOURCE.txt`),
loaded, lowered to the IR and admitted or refused whole by P-lower. Two partitions:

1. **With the table as it stands on this branch.** `allow::Table::global()` as v0.3.0 ships it
   (P-psi, P-stdlib and P-detekt's rows, the integration's additions): what greenlight runs.
   Admission accepts `Verified` rows only, walking the call graph by name and arity, and a
   member on a receiver lowering does not type needs every row of that name and arity verified.
   It changes by itself as rows are added and verified.
2. **Language only.** `admit::AssumeRows`: every PSI, stdlib and detekt member, constructor and
   default-imported function is assumed present and `Verified`, except the names
   `admit::known_refusal` classifies (type resolution, comment navigation, PSI mutation, regex
   captures, I/O and environment, concurrency, coroutines, reflection, hash order, `try`).
   This is the ceiling the lowering and the language subset allow; the table can only lower it.
   It is a heuristic view (a lower-case name on a library receiver that no project declaration
   has is taken for a member), not a promise that each admitted rule matches detekt.

Each rule is counted once, by its first blocking construct (in the order admission walks the
graph: constructor, then the visitor overrides). A rule refused for `typed` may have other
blockers too. Helper code in another module of the same repository (appKODE's `shared/`) is not
lowered into the rule's module: a name imported from it is `unknown-class` / `unknown-member`.

Regenerate (add `GL_PARTITION_LIST=1` for every refusal, one per line):

```
GL_CORPUS=~/scratch/detekt-custom-corpus GL_PARTITION_OUT=tools/rulesrc/CORPUS-PARTITION.md \
  cargo test --test rulesrc_admit corpus_partition -- --ignored
```

then restore this header. Run on 2026-12-10 (v0.3.0 integration, `run::EXECUTION` on).

## With the table as it stands on this branch

46 repos, 50 modules, 325 rules: **93 admitted (28.6%)**, 232 refused.

Refusals by kind (each rule counted once, by its first blocking construct):

| kind | rules | example |
|---|---:|---|
| unknown-member | 102 | AChep__keyguard-app: `calleeExpression` (unknown-member:calleeExpression) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/ComposeFreeSource.kt:101:33 via visitDotQualifiedExpression > referencedName |
| typed | 69 | AChep__keyguard-app: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/AndroidIncompatibleListOperation.kt:45:5 |
| unknown-class | 18 | appKODE__detekt-rules-compose: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:10:26 |
| psi-mutation | 17 | Faire__faire-detekt-rules: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression |
| comment-navigation | 7 | DataDog__dd-sdk-android: `override fun visitComment` (comment-navigation) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/TodoWithoutTask.kt:50:18 |
| provider | 5 | SkyHanniStudios__SkyHanni: `ConcurrentHashMap (concurrency)` (provider) at detekt/src/main/kotlin/repo/RepoPatternContext.kt:9:25 via RepoRuleSetProvider > instance > RepoPatternContext() |
| io-env | 3 | DataDog__dd-sdk-android: `File` (io-env) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiSurface.kt:37:9 |
| nested-visitor | 3 | santimattius__structured-coroutines: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/rules/LoopWithoutYieldRule.kt:167:26 via visitForExpression > checkLoop > checksIsActive |
| reflection | 2 | airbnb__viaduct: `member::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiAnnotationConflictRule.kt:41:67 via visitClassOrObject > reportConflict |
| unknown-hook | 2 | DataDog__dd-sdk-android: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/UnsafeThirdPartyFunctionCall.kt:86:18 |
| hash-order | 1 | garfiec__Librechat-Mobile: `HashMap` (hash-order) at detekt-rules/src/main/kotlin/com/garfiec/librechat/detekt/AccountScopedDaoRule.kt:166:33 |
| static-dispatch | 1 | DataDog__dd-sdk-android: `.isPrivate(…)` (static-dispatch) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PackageNameVisibility.kt:49:42 |
| syntax | 1 | RBusarow__Dispatch: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via HardCodedDispatcher() > Matcher() |
| try-catch | 1 | xebia-functional__xef: `try { … }` (try-catch) at detekt-rules/src/main/kotlin/org/example/detekt/PublicDataClassConstructorWithValueParameters.kt:25:5 |

Top refusal reasons (kind with its detail):

| reason | rules |
|---|---:|
| `typed` | 69 |
| `unknown-member:Regex()` | 26 |
| `psi-mutation` | 17 |
| `comment-navigation` | 7 |
| `provider` | 5 |
| `unknown-member:KtElement.containingClass` | 5 |
| `unknown-member:asName` | 5 |
| `io-env` | 3 |
| `nested-visitor` | 3 |
| `unknown-member:KtPsiSourceFileLinesMapping` | 3 |
| `unknown-member:Name.identifier` | 3 |
| `unknown-member:PsiElement.isAncestor` | 3 |
| `unknown-member:path` | 3 |
| `unknown-member:primaryConstructorParameters` | 3 |
| `unknown-member:properties` | 3 |
| `unknown-member:referenceExpression` | 3 |
| `reflection` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer` | 2 |
| `unknown-hook:visitResolvedFunctionCall` | 2 |
| `unknown-member:Debt.Debt` | 2 |
| `unknown-member:KtTokens.DATA_KEYWORD` | 2 |
| `unknown-member:KtTokens.EXCLEXCL` | 2 |
| `unknown-member:chars` | 2 |
| `unknown-member:fileAnnotationList` | 2 |
| `unknown-member:getCalleeExpressionIfAny` | 2 |
| `unknown-member:textOffset` | 2 |
| `hash-order` | 1 |
| `static-dispatch` | 1 |
| `syntax:inner class` | 1 |
| `try-catch` | 1 |
| `unknown-member:Entity.Companion` | 1 |
| `unknown-member:KtPsiUtil.deparenthesize` | 1 |

By repo:

| repo | modules | rules | admitted |
|---|---:|---:|---:|
| AChep__keyguard-app | 1 | 5 | 1 |
| Certora__CertoraProver | 1 | 7 | 0 |
| DataDog__dd-sdk-android | 1 | 11 | 0 |
| DavidVentura__offline-translator | 1 | 1 | 0 |
| Faire__faire-detekt-rules | 1 | 36 | 4 |
| Ivy-Apps__detekt-explicit | 1 | 5 | 0 |
| MartinStyk__apk-analyzer | 1 | 20 | 11 |
| MateriiApps__Gloom | 1 | 1 | 0 |
| PrimalHQ__primal-android-app | 1 | 2 | 2 |
| ProtonMail__android-mail | 1 | 1 | 1 |
| ProtonVPN__android-app | 1 | 1 | 0 |
| RBusarow__Dispatch | 1 | 2 | 0 |
| RevenueCat__purchases-android | 1 | 3 | 2 |
| SkyHanniStudios__SkyHanni | 1 | 19 | 1 |
| UnitTestBot__usvm | 1 | 2 | 0 |
| VKCOM__vkid-android-sdk | 1 | 3 | 0 |
| VKCOM__vkompose | 1 | 2 | 0 |
| airbnb__viaduct | 1 | 4 | 1 |
| airwallex__airwallex-payment-android | 1 | 1 | 0 |
| anthropics__anthropic-sdk-java | 1 | 20 | 5 |
| appKODE__detekt-rules-compose | 3 | 34 | 0 |
| aws__aws-toolkit-jetbrains | 1 | 4 | 0 |
| bitwarden__android | 1 | 1 | 1 |
| cashapp__misk | 1 | 1 | 0 |
| corda__corda | 1 | 1 | 0 |
| detekt__detekt-custom-rule-template | 1 | 1 | 1 |
| divkit__divkit | 2 | 2 | 0 |
| element-hq__element-x-android | 1 | 2 | 2 |
| garfiec__Librechat-Mobile | 1 | 4 | 0 |
| getknit__knit | 1 | 2 | 0 |
| greenart7c3__Amber | 1 | 1 | 0 |
| hbmartin__hbmartin-detekt-rules | 1 | 15 | 3 |
| inovait__kotlinova | 1 | 1 | 0 |
| jonapoul__aktual | 1 | 5 | 2 |
| kakao__prevue | 1 | 12 | 1 |
| livekit__client-sdk-android | 1 | 1 | 1 |
| mapbox__mapbox-search-android | 1 | 1 | 1 |
| mozilla-firefox__firefox | 2 | 13 | 9 |
| oss-review-toolkit__ort | 1 | 4 | 0 |
| proto-at-block__bitkey | 1 | 6 | 6 |
| santimattius__structured-coroutines | 1 | 41 | 29 |
| tangem__tangem-app-android | 1 | 1 | 1 |
| torlando-tech__columba | 1 | 12 | 6 |
| typesafegithub__github-workflows-kt | 1 | 1 | 1 |
| woocommerce__woocommerce-android | 1 | 11 | 1 |
| xebia-functional__xef | 1 | 2 | 0 |

## Language only: every PSI, stdlib and detekt row assumed present and verified

46 repos, 50 modules, 325 rules: **179 admitted (55.1%)**, 146 refused.

Refusals by kind (each rule counted once, by its first blocking construct):

| kind | rules | example |
|---|---:|---|
| typed | 70 | AChep__keyguard-app: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/AndroidIncompatibleListOperation.kt:45:5 |
| psi-mutation | 20 | Faire__faire-detekt-rules: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/AlwaysUseIsTrueOrIsFalse.kt:58:11 |
| unknown-class | 18 | appKODE__detekt-rules-compose: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:10:26 |
| comment-navigation | 8 | DataDog__dd-sdk-android: `override fun visitComment` (comment-navigation) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/TodoWithoutTask.kt:50:18 |
| io-env | 7 | DataDog__dd-sdk-android: `File` (io-env) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiSurface.kt:37:9 |
| provider | 5 | SkyHanniStudios__SkyHanni: `ConcurrentHashMap (concurrency)` (provider) at detekt/src/main/kotlin/repo/RepoPatternContext.kt:9:25 via RepoRuleSetProvider > instance > RepoPatternContext() |
| nested-visitor | 3 | santimattius__structured-coroutines: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/rules/LoopWithoutYieldRule.kt:167:26 via visitForExpression > checkLoop > checksIsActive |
| reflection | 3 | airbnb__viaduct: `this::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiStabilityAnnotationRequiredRule.kt:188:93 via visitDeclaration > renderName |
| syntax | 3 | ProtonVPN__android-app: `*INJECT_SCOPE_ANNOTATIONS` (syntax:spread argument) at detekt-custom-rules/src/main/java/com/protonvpn/detektcustomrules/MissingInjectScope.kt:49:44 |
| try-catch | 3 | Ivy-Apps__detekt-explicit: `try { … }` (try-catch) at src/main/kotlin/com/github/ivy/explicit/util/Message.kt:17:26 via visitClass > failureMessage > functionSignature |
| unknown-hook | 2 | DataDog__dd-sdk-android: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/UnsafeThirdPartyFunctionCall.kt:86:18 |
| hash-order | 1 | garfiec__Librechat-Mobile: `HashMap` (hash-order) at detekt-rules/src/main/kotlin/com/garfiec/librechat/detekt/AccountScopedDaoRule.kt:166:33 |
| regex-captures | 1 | torlando-tech__columba: `groupValues` (regex-captures) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/FabClearanceRule.kt:107:17 via visitCallExpression > hasClearance |
| static-dispatch | 1 | DataDog__dd-sdk-android: `.isPrivate(…)` (static-dispatch) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PackageNameVisibility.kt:49:42 |
| unknown-member | 1 | hbmartin__hbmartin-detekt-rules: `parameters` (unknown-member:parameters) at src/main/kotlin/me/haroldmartin/detektrules/NoCallbacksInFunctions.kt:82:39 via visitNamedFunction > get functionTypeParameters |

Top refusal reasons (kind with its detail):

| reason | rules |
|---|---:|
| `typed` | 70 |
| `psi-mutation` | 20 |
| `comment-navigation` | 8 |
| `io-env` | 7 |
| `provider` | 5 |
| `nested-visitor` | 3 |
| `reflection` | 3 |
| `try-catch` | 3 |
| `syntax:inner class` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer` | 2 |
| `unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer` | 2 |
| `unknown-hook:visitResolvedFunctionCall` | 2 |
| `hash-order` | 1 |
| `regex-captures` | 1 |
| `static-dispatch` | 1 |
| `syntax:spread argument` | 1 |
| `unknown-member:parameters` | 1 |

By repo:

| repo | modules | rules | admitted |
|---|---:|---:|---:|
| AChep__keyguard-app | 1 | 5 | 2 |
| Certora__CertoraProver | 1 | 7 | 0 |
| DataDog__dd-sdk-android | 1 | 11 | 1 |
| DavidVentura__offline-translator | 1 | 1 | 1 |
| Faire__faire-detekt-rules | 1 | 36 | 11 |
| Ivy-Apps__detekt-explicit | 1 | 5 | 3 |
| MartinStyk__apk-analyzer | 1 | 20 | 19 |
| MateriiApps__Gloom | 1 | 1 | 1 |
| PrimalHQ__primal-android-app | 1 | 2 | 2 |
| ProtonMail__android-mail | 1 | 1 | 1 |
| ProtonVPN__android-app | 1 | 1 | 0 |
| RBusarow__Dispatch | 1 | 2 | 0 |
| RevenueCat__purchases-android | 1 | 3 | 3 |
| SkyHanniStudios__SkyHanni | 1 | 19 | 6 |
| UnitTestBot__usvm | 1 | 2 | 2 |
| VKCOM__vkid-android-sdk | 1 | 3 | 3 |
| VKCOM__vkompose | 1 | 2 | 0 |
| airbnb__viaduct | 1 | 4 | 1 |
| airwallex__airwallex-payment-android | 1 | 1 | 1 |
| anthropics__anthropic-sdk-java | 1 | 20 | 13 |
| appKODE__detekt-rules-compose | 3 | 34 | 0 |
| aws__aws-toolkit-jetbrains | 1 | 4 | 3 |
| bitwarden__android | 1 | 1 | 1 |
| cashapp__misk | 1 | 1 | 0 |
| corda__corda | 1 | 1 | 1 |
| detekt__detekt-custom-rule-template | 1 | 1 | 1 |
| divkit__divkit | 2 | 2 | 1 |
| element-hq__element-x-android | 1 | 2 | 2 |
| garfiec__Librechat-Mobile | 1 | 4 | 3 |
| getknit__knit | 1 | 2 | 2 |
| greenart7c3__Amber | 1 | 1 | 0 |
| hbmartin__hbmartin-detekt-rules | 1 | 15 | 7 |
| inovait__kotlinova | 1 | 1 | 0 |
| jonapoul__aktual | 1 | 5 | 3 |
| kakao__prevue | 1 | 12 | 3 |
| livekit__client-sdk-android | 1 | 1 | 1 |
| mapbox__mapbox-search-android | 1 | 1 | 1 |
| mozilla-firefox__firefox | 2 | 13 | 13 |
| oss-review-toolkit__ort | 1 | 4 | 0 |
| proto-at-block__bitkey | 1 | 6 | 6 |
| santimattius__structured-coroutines | 1 | 41 | 38 |
| tangem__tangem-app-android | 1 | 1 | 1 |
| torlando-tech__columba | 1 | 12 | 10 |
| typesafegithub__github-workflows-kt | 1 | 1 | 1 |
| woocommerce__woocommerce-android | 1 | 11 | 10 |
| xebia-functional__xef | 1 | 2 | 1 |

