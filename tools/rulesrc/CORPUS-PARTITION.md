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

46 repos, 50 modules, 325 rules: **153 admitted (47.1%)**, 172 refused.

Refusals by kind (each rule counted once, by its first blocking construct):

| kind | rules | example |
|---|---:|---|
| typed | 69 | AChep__keyguard-app: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/AndroidIncompatibleListOperation.kt:45:5 |
| unknown-member | 35 | AChep__keyguard-app: `calleeExpression` (unknown-member:calleeExpression) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/ComposeFreeSource.kt:101:33 via visitDotQualifiedExpression > referencedName |
| psi-mutation | 20 | Faire__faire-detekt-rules: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression |
| unknown-class | 18 | appKODE__detekt-rules-compose: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:10:26 |
| comment-navigation | 8 | DataDog__dd-sdk-android: `override fun visitComment` (comment-navigation) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/TodoWithoutTask.kt:50:18 |
| provider | 5 | SkyHanniStudios__SkyHanni: `ConcurrentHashMap (concurrency)` (provider) at detekt/src/main/kotlin/repo/RepoPatternContext.kt:9:25 via RepoRuleSetProvider > instance > RepoPatternContext() |
| io-env | 3 | DataDog__dd-sdk-android: `File` (io-env) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiSurface.kt:37:9 |
| nested-visitor | 3 | santimattius__structured-coroutines: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/rules/LoopWithoutYieldRule.kt:167:26 via visitForExpression > checkLoop > checksIsActive |
| reflection | 2 | airbnb__viaduct: `member::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiAnnotationConflictRule.kt:41:67 via visitClassOrObject > reportConflict |
| syntax | 2 | RBusarow__Dispatch: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via visitImportDirective > matches |
| try-catch | 2 | Ivy-Apps__detekt-explicit: `try { … }` (try-catch) at src/main/kotlin/com/github/ivy/explicit/util/Message.kt:17:26 via visitNamedFunction > failureMessage > functionSignature |
| unknown-hook | 2 | DataDog__dd-sdk-android: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/UnsafeThirdPartyFunctionCall.kt:86:18 |
| hash-order | 1 | garfiec__Librechat-Mobile: `HashMap` (hash-order) at detekt-rules/src/main/kotlin/com/garfiec/librechat/detekt/AccountScopedDaoRule.kt:166:33 |
| regex-captures | 1 | torlando-tech__columba: `MatchResult.groupValues` (regex-captures) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/FabClearanceRule.kt:107:17 via visitCallExpression > hasClearance |
| static-dispatch | 1 | DataDog__dd-sdk-android: `.isPrivate(…)` (static-dispatch) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PackageNameVisibility.kt:49:42 |

Top refusal reasons (kind with its detail):

| reason | rules |
|---|---:|
| `typed` | 69 |
| `psi-mutation` | 20 |
| `comment-navigation` | 8 |
| `provider` | 5 |
| `io-env` | 3 |
| `nested-visitor` | 3 |
| `unknown-member:KtPsiSourceFileLinesMapping` | 3 |
| `unknown-member:path` | 3 |
| `reflection` | 2 |
| `syntax:inner class` | 2 |
| `try-catch` | 2 |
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
| `unknown-member:calleeExpression` | 2 |
| `unknown-member:chars` | 2 |
| `unknown-member:isOverride` | 2 |
| `unknown-member:nameAsSafeName` | 2 |
| `unknown-member:renderName` | 2 |
| `hash-order` | 1 |
| `regex-captures` | 1 |
| `static-dispatch` | 1 |
| `unknown-member:Entity.Companion` | 1 |
| `unknown-member:PsiElement.getChildrenOfType` | 1 |
| `unknown-member:PsiTreeUtil.findChildOfType` | 1 |
| `unknown-member:ThresholdedCodeSmell()` | 1 |
| `unknown-member:absolutePath` | 1 |
| `unknown-member:argumentIndex` | 1 |
| `unknown-member:arguments` | 1 |
| `unknown-member:config` | 1 |
| `unknown-member:containingNonLocalDeclaration` | 1 |
| `unknown-member:empty` | 1 |

Every refusal:

```
AChep__keyguard-app keyguard > AndroidIncompatibleListOperation: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/AndroidIncompatibleListOperation.kt:45:5
AChep__keyguard-app keyguard > ComposeFreeSource: `calleeExpression` (unknown-member:calleeExpression) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/ComposeFreeSource.kt:101:33 via visitDotQualifiedExpression > referencedName
AChep__keyguard-app keyguard > MutablePersistedFlowTypeSafety: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/MutablePersistedFlowTypeSafety.kt:52:5
AChep__keyguard-app keyguard > MutablePersistedFlowDuplicateKey: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/MutablePersistedFlowDuplicateKey.kt:37:5
Certora__CertoraProver certora > ImportStdCollections: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/ImportStdCollections.kt:32:1
Certora__CertoraProver certora > MustHaveKSerializable: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/MustHaveKSerializable.kt:27:1
Certora__CertoraProver certora > KSerializableBaseClassRequirements: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/KSerializableBaseClassRequirements.kt:26:1
Certora__CertoraProver certora > SerializableObjectNeedsReadResolve: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/SerializableObjectNeedsReadResolve.kt:29:1
Certora__CertoraProver certora > SerializedPropertyRequirements: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/SerializedPropertyRequirements.kt:32:1
Certora__CertoraProver certora > CVLErrorsNeedDocs: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/CVLErrorsNeedDocs.kt:32:1
Certora__CertoraProver certora > Deprecation: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/Deprecation.kt:34:1
DataDog__dd-sdk-android datadog > CheckInternal: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/CheckInternal.kt:26:5
DataDog__dd-sdk-android datadog > InvalidStringFormat: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/InvalidStringFormat.kt:41:5
DataDog__dd-sdk-android datadog > PackageNameVisibility: `.isPrivate(…)` (static-dispatch) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PackageNameVisibility.kt:49:42
DataDog__dd-sdk-android datadog > PreferTimeProvider: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PreferTimeProvider.kt:32:5
DataDog__dd-sdk-android datadog > RequireInternal: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/RequireInternal.kt:26:5
DataDog__dd-sdk-android datadog > ThreadSafety: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/ThreadSafety.kt:35:5
DataDog__dd-sdk-android datadog > ThrowingInternalException: `containingNonLocalDeclaration` (unknown-member:containingNonLocalDeclaration) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/ext/KtExpressionExt.kt:25:12 via visitThrowExpression > isContainingEntryPointPublic > isContainingDeclarationPublic
DataDog__dd-sdk-android datadog > TodoWithoutTask: `override fun visitComment` (comment-navigation) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/TodoWithoutTask.kt:50:18
DataDog__dd-sdk-android datadog > UnsafeThirdPartyFunctionCall: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/UnsafeThirdPartyFunctionCall.kt:86:18
DataDog__dd-sdk-android datadog-test-pyramid > ApiUsage: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiUsage.kt:59:18
DataDog__dd-sdk-android datadog-test-pyramid > ApiSurface: `File` (io-env) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiSurface.kt:37:9
Faire__faire-detekt-rules FaireRuleSet > AlwaysUseIsTrueOrIsFalse: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotAccessVisibleForTesting: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotAccessVisibleForTesting.kt:32:5
Faire__faire-detekt-rules FaireRuleSet > DoNotAssertIsEqualOnTheResultOfSingle: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotSplitByRegex: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotSplitByRegex.kt:34:5
Faire__faire-detekt-rules FaireRuleSet > DoNotStaticallyImportObjectFunctions: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotStaticallyImportObjectFunctions.kt:41:5
Faire__faire-detekt-rules FaireRuleSet > DoNotUseDirectReceiverReferenceInsideWith: `empty` (unknown-member:empty) at src/main/kotlin/com/faire/detekt/rules/DoNotUseDirectReceiverReferenceInsideWith.kt:15:75
Faire__faire-detekt-rules FaireRuleSet > DoNotUsePropertyAccessInAssert: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotUseHasSizeForEmptyListInAssert: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotUseIsEqualToWhenArgumentIsOne: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotUseIsEqualToWhenArgumentIsZero: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotUseSingleOnFilter: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > DoNotUseSizePropertyInAssert: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotUseSizePropertyInAssert.kt:49:5
Faire__faire-detekt-rules FaireRuleSet > FilterNotNullOverMapNotNullForFiltering: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseOfCollectionInsteadOfEmptyCollection.kt:32:9 via visitCallExpression > visitCallExpression
Faire__faire-detekt-rules FaireRuleSet > NoEmptyLinesInConstructorParameters: `PsiElement.getChildrenOfType` (unknown-member:PsiElement.getChildrenOfType) at src/main/kotlin/com/faire/detekt/rules/NoEmptyLinesInConstructorParameters.kt:77:41 via visitPrimaryConstructor > checkConstructorParameters
Faire__faire-detekt-rules FaireRuleSet > NoNonPrivateGlobalVariables: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/NoNonPrivateGlobalVariables.kt:38:11
Faire__faire-detekt-rules FaireRuleSet > PreferIgnoreCase: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > PreventBannedImports: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/PreventBannedImports.kt:63:13
Faire__faire-detekt-rules FaireRuleSet > ReturnValueOfLetMustBeUsed: `nextSibling` (comment-navigation) at src/main/kotlin/com/faire/detekt/rules/ReturnValueOfLetMustBeUsed.kt:85:21 via visitCallExpression > isSingleLineFunction
Faire__faire-detekt-rules FaireRuleSet > UseEntriesInsteadOfValuesOnEnum: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/UseEntriesInsteadOfValuesOnEnum.kt:29:5
Faire__faire-detekt-rules FaireRuleSet > UseFirstNotNullOf: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via UseFirstNotNullOf() > MapNotNullFollowedByFirstRule() > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseFirstNotNullOfOrNull: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via UseFirstNotNullOfOrNull() > MapNotNullFollowedByFirstRule() > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseFirstOrNullInsteadOfFind: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/UseFirstOrNullInsteadOfFind.kt:40:5
Faire__faire-detekt-rules FaireRuleSet > UseMapNotNullInsteadOfFilterNotNull: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseNoneMatchInsteadOfFirstOrNullIsNull: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseOfCollectionInsteadOfEmptyCollection: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/FilterNotNullOverMapNotNullForFiltering.kt:44:11 via visitCallExpression > visitCallExpression
Faire__faire-detekt-rules FaireRuleSet > UseSetInsteadOfListToSet: `Rule.autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseNoneMatchInsteadOfFirstOrNullIsNull.kt:70:9 via visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression > visitDotQualifiedExpression
Ivy-Apps__detekt-explicit IvyExplicit > DataClassFunctions: `isOverride` (unknown-member:isOverride) at src/main/kotlin/com/github/ivy/explicit/rule/DataClassFunctionsRule.kt:26:25
Ivy-Apps__detekt-explicit IvyExplicit > DataClassTypedIDs: `isOverride` (unknown-member:isOverride) at src/main/kotlin/com/github/ivy/explicit/rule/DataClassTypedIDsRule.kt:37:28
Ivy-Apps__detekt-explicit IvyExplicit > NoImplicitFunctionReturnType: `try { … }` (try-catch) at src/main/kotlin/com/github/ivy/explicit/util/Message.kt:17:26 via visitNamedFunction > failureMessage > functionSignature
Ivy-Apps__detekt-explicit IvyExplicit > UnnecessaryPassThroughClass: `functions` (unknown-member:functions) at src/main/kotlin/com/github/ivy/explicit/rule/UnnecessaryPassThroughClassRule.kt:28:37
MartinStyk__apk-analyzer apkanalyzer > NoComments: `getOwner` (unknown-member:getOwner) at build-logic/detekt-rules/src/main/kotlin/sk/styk/martin/apkanalyzer/detektrules/NoComments.kt:31:56 via visit > describesAppFunction
MartinStyk__apk-analyzer apkanalyzer > AppFunctionKDocRequired: `docComment` (comment-navigation) at build-logic/detekt-rules/src/main/kotlin/sk/styk/martin/apkanalyzer/detektrules/AppFunctionKDocRequired.kt:27:25 via visitNamedFunction > requireKDoc
MartinStyk__apk-analyzer apkanalyzer > NoRawTimeQuantity: `nameAsSafeName` (unknown-member:nameAsSafeName) at build-logic/detekt-rules/src/main/kotlin/sk/styk/martin/apkanalyzer/detektrules/RawQuantityRules.kt:109:72 via NoRawTimeQuantity() > RawQuantityRule() > visitParameter > reportRawQuantity
MartinStyk__apk-analyzer apkanalyzer > NoRawByteSize: `nameAsSafeName` (unknown-member:nameAsSafeName) at build-logic/detekt-rules/src/main/kotlin/sk/styk/martin/apkanalyzer/detektrules/RawQuantityRules.kt:109:72 via NoRawByteSize() > RawQuantityRule() > visitParameter > reportRawQuantity
MateriiApps__Gloom Gloom > ModifierLastAtCallSite: `argumentIndex` (unknown-member:argumentIndex) at lint/rules/src/main/kotlin/gloom/rules/ModifierLastAtCallSite.kt:60:25
ProtonVPN__android-app ProtonVPN > MissingInjectScope: `Debt.Debt` (unknown-member:Debt.Debt) at detekt-custom-rules/src/main/java/com/protonvpn/detektcustomrules/MissingInjectScope.kt:41:9
RBusarow__Dispatch dispatch > AndroidXLifecycleScope: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via visitImportDirective > matches
RBusarow__Dispatch dispatch > HardCodedDispatcher: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via HardCodedDispatcher() > Matcher()
SkyHanniStudios__SkyHanni CompatRules > MinecraftCompat: `path` (unknown-member:path) at detekt/src/main/kotlin/compat/MinecraftCompat.kt:26:59 via visitProperty > shouldIgnore
SkyHanniStudios__SkyHanni CompatRules > VanillaItemStackImport: `path` (unknown-member:path) at detekt/src/main/kotlin/compat/VanillaItemStackImport.kt:13:67
SkyHanniStudios__SkyHanni FormattingRules > CustomAnnotationSpacing: `siblings` (comment-navigation) at detekt/src/main/kotlin/formatting/CustomAnnotationSpacing.kt:20:53
SkyHanniStudios__SkyHanni FormattingRules > CustomCommentSpacing: `override fun visitComment` (comment-navigation) at detekt/src/main/kotlin/formatting/CustomCommentSpacing.kt:13:18
SkyHanniStudios__SkyHanni FormattingRules > StorageVarOrVal: `RequiresAnalysisApi` (typed) at detekt/src/main/kotlin/formatting/StorageVarOrVal.kt:20:41
SkyHanniStudios__SkyHanni ImportRules > CustomImportOrdering: `KtPsiSourceFileLinesMapping` (unknown-member:KtPsiSourceFileLinesMapping) at detekt/src/main/kotlin/imports/CustomImportOrdering.kt:175:46
SkyHanniStudios__SkyHanni potential-bugs > ImmutableTypesWithExpectedInteriorMutabilityInConfig: `RequiresAnalysisApi` (typed) at detekt/src/main/kotlin/potentialbugs/ImmutableTypesWithExpectedInteriorMutabilityInConfig.kt:19:78
SkyHanniStudios__SkyHanni potential-bugs > StorageNeedsExpose: `KtPsiSourceFileLinesMapping` (unknown-member:KtPsiSourceFileLinesMapping) at detekt/src/main/kotlin/imports/CustomImportOrdering.kt:175:46 via visitKtFile > visitKtFile > visitKtFile
SkyHanniStudios__SkyHanni potential-bugs > NonStorageDoesntNeedExpose: `KtPsiSourceFileLinesMapping` (unknown-member:KtPsiSourceFileLinesMapping) at detekt/src/main/kotlin/imports/CustomImportOrdering.kt:175:46 via visitKtFile > visitKtFile > visitKtFile
SkyHanniStudios__SkyHanni RepoRules > SkullTexturesUseRepo: `ConcurrentHashMap (concurrency)` (provider) at detekt/src/main/kotlin/repo/RepoPatternContext.kt:9:25 via RepoRuleSetProvider > instance > RepoPatternContext()
SkyHanniStudios__SkyHanni RepoRules > RepoPatternRegexTestFailed: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:20:59
SkyHanniStudios__SkyHanni RepoRules > RepoPatternRegexTestMissing: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:21:60
SkyHanniStudios__SkyHanni RepoRules > RepoPatternUnnamedGroup: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:22:56
SkyHanniStudios__SkyHanni RepoRules > RepoPatternPassesShapeRequirement: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:23:66
UnitTestBot__usvm usvm > NestedCallArguments: `maxOfOrNull` (unknown-member:maxOfOrNull) at usvm-detekt-rules/src/main/kotlin/org/usvm/detekt/NestedCallArguments.kt:54:10 via visitCallExpression > argumentCallDepth
VKCOM__vkid-android-sdk ui-tests > TestClassNamingRule: `Debt.Debt` (unknown-member:Debt.Debt) at sdk/core/detekt-rules/src/main/kotlin/com/vk/id/detekt/uitests/TestClassNamingRule.kt:17:16
VKCOM__vkid-android-sdk ui-tests > TestMethodNamingRule: `ThresholdedCodeSmell(…)` (unknown-member:ThresholdedCodeSmell()) at sdk/core/detekt-rules/src/main/kotlin/com/vk/id/detekt/uitests/TestMethodNamingRule.kt:51:17
VKCOM__vkompose vkompose > NonSkippableComposable: `@RequiresTypeResolution` (typed) at rules/detekt/src/main/kotlin/com/vk/detekt/compose/NonSkippableComposable.kt:17:1
VKCOM__vkompose vkompose > ParamsComparedByRef: `@RequiresTypeResolution` (typed) at rules/detekt/src/main/kotlin/com/vk/detekt/compose/ParamsComparedByRef.kt:19:1
airbnb__viaduct viaduct-detekt-rules > ApiStabilityAnnotationRequired: `path` (unknown-member:path) at build-logic/common/src/main/kotlin/detekt/ApiStabilityAnnotationRequiredRule.kt:108:85 via visitDeclaration > isVirtualFile
airbnb__viaduct viaduct-detekt-rules > ApiAnnotationConflict: `member::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiAnnotationConflictRule.kt:41:67 via visitClassOrObject > reportConflict
airbnb__viaduct viaduct-detekt-rules > SingleApiAnnotation: `dcl::class` (reflection) at build-logic/common/src/main/kotlin/detekt/SingleApiAnnotationRule.kt:28:62
anthropics__anthropic-sdk-java anthropic > BuilderNullableSetterMissingOptionalOverload: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/BuilderNullableSetterMissingOptionalOverload.kt:19:1
anthropics__anthropic-sdk-java anthropic > InternalMemberMissingJvmSynthetic: `renderName` (unknown-member:renderName) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/PsiUtil.kt:91:57 via visitProperty > checkProperty > hasAnyJvmSynthetic > hasUseSiteAnnotation
anthropics__anthropic-sdk-java anthropic > KotlinOnlyTypeInPublicApi: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/KotlinOnlyTypeInPublicApi.kt:28:1
anthropics__anthropic-sdk-java anthropic > NullablePublicReturn: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/NullablePublicReturn.kt:24:1
anthropics__anthropic-sdk-java anthropic > OptionalOrElseNull: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/OptionalOrElseNull.kt:20:1
anthropics__anthropic-sdk-java anthropic > PublicConstructor: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/PublicConstructor.kt:23:1
anthropics__anthropic-sdk-java anthropic > PublicPropertyMissingJvmName: `renderName` (unknown-member:renderName) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/PsiUtil.kt:91:57 via visitProperty > check > hasUseSiteAnnotation
anthropics__anthropic-sdk-java anthropic > RuntimeExceptionSubclass: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/RuntimeExceptionSubclass.kt:20:1
anthropics__anthropic-sdk-java anthropic > ThrowableSubclassNaming: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/ThrowableSubclassNaming.kt:15:1
appKODE__detekt-rules-compose compose > ModifierHeightWithText: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:10:26
appKODE__detekt-rules-compose compose > ReusedModifierInstance: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ReusedModifierInstance.kt:9:1
appKODE__detekt-rules-compose compose > PublicComposablePreview: `PublicComposablePreviewAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/PublicComposablePreview.kt:10:26
appKODE__detekt-rules-compose compose > ComposableEventParameterNaming: `ComposableEventParameterNamingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableEventParameterNaming.kt:10:26
appKODE__detekt-rules-compose compose > UnnecessaryEventHandlerParameter: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryEventHandlerParameter.kt:9:1
appKODE__detekt-rules-compose compose > ComposableParametersOrdering: `ComposableParametersOrderingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableParametersOrdering.kt:18:5
appKODE__detekt-rules-compose compose > ModifierDefaultValue: `ModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierDefaultValue.kt:10:26
appKODE__detekt-rules-compose compose > MissingModifierDefaultValue: `MissingModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/MissingModifierDefaultValue.kt:13:34
appKODE__detekt-rules-compose compose > TopLevelComposableFunctions: `TopLevelComposableFunctionsAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/TopLevelComposableFunctions.kt:17:5
appKODE__detekt-rules-compose compose > ComposableFunctionName: `ComposableFunctionNameAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableFunctionName.kt:10:26
appKODE__detekt-rules-compose compose > ConditionCouldBeLifted: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ConditionCouldBeLifted.kt:10:1
appKODE__detekt-rules-compose compose > UnnecessaryLayoutWrapper: `UnnecessaryLayoutWrapperAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryLayoutWrapper.kt:10:26
appKODE__detekt-rules-compose compose > StateReadCouldBeLowered: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/StateReadCouldBeLowered.kt:10:1
appKODE__detekt-rules-compose compose > NonImmutableDataClassParameter: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/NonImmutableDataClassParameter.kt:11:1
appKODE__detekt-rules-compose compose > PartiallyUsedViewState: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/PartiallyUsedViewState.kt:11:1
appKODE__detekt-rules-compose compose > UnwrappedValueClassImageModel: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnwrappedValueClassImageModel.kt:10:1
appKODE__detekt-rules-compose compose > UnnecessaryModifierArgument: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryModifierArgument.kt:9:1
appKODE__detekt-rules-compose compose > ModifierHeightWithText: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:11:26
appKODE__detekt-rules-compose compose > ReusedModifierInstance: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ReusedModifierInstance.kt:13:94
appKODE__detekt-rules-compose compose > PublicComposablePreview: `PublicComposablePreviewAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/PublicComposablePreview.kt:11:26
appKODE__detekt-rules-compose compose > ComposableEventParameterNaming: `ComposableEventParameterNamingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableEventParameterNaming.kt:11:26
appKODE__detekt-rules-compose compose > UnnecessaryEventHandlerParameter: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryEventHandlerParameter.kt:11:68
appKODE__detekt-rules-compose compose > ComposableParametersOrdering: `ComposableParametersOrderingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableParametersOrdering.kt:19:5
appKODE__detekt-rules-compose compose > ModifierDefaultValue: `ModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierDefaultValue.kt:11:26
appKODE__detekt-rules-compose compose > MissingModifierDefaultValue: `MissingModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/MissingModifierDefaultValue.kt:14:34
appKODE__detekt-rules-compose compose > TopLevelComposableFunctions: `TopLevelComposableFunctionsAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/TopLevelComposableFunctions.kt:18:5
appKODE__detekt-rules-compose compose > ComposableFunctionName: `ComposableFunctionNameAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableFunctionName.kt:11:26
appKODE__detekt-rules-compose compose > ConditionCouldBeLifted: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ConditionCouldBeLifted.kt:14:69
appKODE__detekt-rules-compose compose > UnnecessaryLayoutWrapper: `UnnecessaryLayoutWrapperAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryLayoutWrapper.kt:11:26
appKODE__detekt-rules-compose compose > StateReadCouldBeLowered: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/StateReadCouldBeLowered.kt:14:83
appKODE__detekt-rules-compose compose > NonImmutableDataClassParameter: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/NonImmutableDataClassParameter.kt:14:3
appKODE__detekt-rules-compose compose > PartiallyUsedViewState: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/PartiallyUsedViewState.kt:14:3
appKODE__detekt-rules-compose compose > UnwrappedValueClassImageModel: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnwrappedValueClassImageModel.kt:13:3
appKODE__detekt-rules-compose compose > UnnecessaryModifierArgument: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryModifierArgument.kt:14:3
aws__aws-toolkit-jetbrains CustomDetektRules > LazyLog: `RequiresAnalysisApi` (typed) at detekt-rules/src/software/aws/toolkits/gradle/detekt/rules/LazyLogRule.kt:22:5
cashapp__misk detektive > AnnotatePublicApisWithJvmOverloads: `RequiresAnalysisApi` (typed) at detektive/src/main/kotlin/cash/detektive/javacompat/AnnotatePublicApisWithJvmOverloads.kt:30:3
divkit__divkit divkit > deprecated-api: `@RequiresTypeResolution` (typed) at json-builder/kotlin/lint-rules/src/main/kotlin/com/yandex/divkit/detekt/rule/DeprecatedApiRule.kt:34:1
garfiec__Librechat-Mobile librechat > AccountScopedDao: `HashMap` (hash-order) at detekt-rules/src/main/kotlin/com/garfiec/librechat/detekt/AccountScopedDaoRule.kt:166:33
getknit__knit knit > BarePeriodicLoop: `setOfNotNull` (unknown-member:setOfNotNull) at detekt-rules/src/main/kotlin/app/getknit/knit/detekt/BarePeriodicLoop.kt:145:16 via visitWhileExpression > leaves > leavesThrough > labelsOf
greenart7c3__Amber amber > NoComments: `URI` (io-env) at tools/detekt-rules/src/main/kotlin/com/greenart7c3/nostrsigner/tools/detekt/NoComments.kt:19:9
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidFirstOrLastOnList: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidFirstOrLastOnList.kt:43:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidMutableCollections: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidMutableCollections.kt:67:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidToIntOrThrowingConversions: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidToIntOrThrowingConversions.kt:35:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidVarsExceptWithDelegate: `config` (unknown-member:config) at src/main/kotlin/me/haroldmartin/detektrules/AvoidVarsExceptWithDelegate.kt:38:50
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > MutableTypeShouldBePrivate: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/MutableTypeShouldBePrivate.kt:55:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoCallbacksInFunctions: `isInline` (unknown-member:isInline) at src/main/kotlin/me/haroldmartin/detektrules/NoCallbacksInFunctions.kt:56:37
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoDeferredResultInPublicApi: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/NoDeferredResultInPublicApi.kt:33:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoUncheckedIndexing: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/NoUncheckedIndexing.kt:43:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoVarsInConstructor: `identifierName` (unknown-member:identifierName) at src/main/kotlin/me/haroldmartin/detektrules/NoVarsInConstructor.kt:44:42
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > WhenBranchSingleLineOrBraces: `nextSibling` (comment-navigation) at src/main/kotlin/me/haroldmartin/detektrules/WhenBranchSingleLineOrBraces.kt:44:29
inovait__kotlinova kotlinovanavigation > NavigationSerializable: `RequiresAnalysisApi` (typed) at navigation/navigation-detekt/src/main/java/si/inova/kotlinova/navigation/detekt/NavigationSerializable.kt:38:4
jonapoul__aktual aktual > InvalidComposeLazyKey: `RequiresAnalysisApi` (typed) at detekt-rules/src/main/kotlin/aktual/detekt/rules/InvalidComposeLazyKey.kt:21:3
jonapoul__aktual aktual > RedundantQualifier: `RequiresAnalysisApi` (typed) at detekt-rules/src/main/kotlin/aktual/detekt/rules/RedundantQualifier.kt:116:3
kakao__prevue prevue > BlockingFuture: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/BlockingFuture.kt:16:88
kakao__prevue prevue > IgnoredRename: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/IgnoredRename.kt:13:68
kakao__prevue prevue > DiscardedCatchingResult: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/DiscardedCatchingResult.kt:19:84
kakao__prevue prevue > SynchronizedThis: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/SynchronizedThis.kt:14:80
kakao__prevue prevue > FormatWithoutLocale: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/FormatWithoutLocale.kt:18:76
kakao__prevue prevue > UndocumentedEmptyCatch: `nextLeaf` (comment-navigation) at tools/lint/rules/src/main/kotlin/prevue/lint/UndocumentedEmptyCatch.kt:24:32 via visitCatchSection > hasSameLineComment
kakao__prevue prevue > StringWhenDefault: `calleeExpression` (unknown-member:calleeExpression) at tools/lint/rules/src/main/kotlin/prevue/lint/StringWhenDefault.kt:51:42 via visitWhenExpression > signalsFailure
kakao__prevue prevue > InjectedDefault: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/InjectedDefault.kt:20:5
kakao__prevue prevue > DirectDispatchers: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/DirectDispatchers.kt:16:83
kakao__prevue prevue > ThreadDevice: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/ThreadDevice.kt:17:5
mozilla-firefox__firefox mozilla-detekt-rules > MozillaBannedPropertyAccess: `chars` (unknown-member:chars) at mobile/android/fenix/mozilla-detekt-rules/src/main/java/org/mozilla/fenix/detektrules/perf/MozillaBannedPropertyAccess.kt:35:60
mozilla-firefox__firefox mozilla-detekt-rules > MozillaStrictModeSuppression: `chars` (unknown-member:chars) at mobile/android/fenix/mozilla-detekt-rules/src/main/java/org/mozilla/fenix/detektrules/perf/MozillaStrictModeSuppression.kt:50:61 via visitCallExpression > reportIfCallStrictModeSetPolicy
mozilla-firefox__firefox acorn-detekt-rules > HardcodedPaddingUsage: `Entity.Companion` (unknown-member:Entity.Companion) at mobile/android/android-components/components/tooling/detekt/src/main/kotlin/mozilla/components/tooling/detekt/acorn/AcornPaddingRule.kt:62:45
oss-review-toolkit__ort ORT > OrtEmptyLineAfterBlock: `allChildren` (comment-navigation) at detekt-rules/src/main/kotlin/OrtEmptyLineAfterBlock.kt:75:5 via visitBlockExpression > checkExpression > hasNewLine
oss-review-toolkit__ort ORT > OrtImportOrder: `AutoCorrectable` (psi-mutation) at detekt-rules/src/main/kotlin/OrtImportOrder.kt:46:79
oss-review-toolkit__ort ORT > OrtPackageNaming: `absolutePath` (unknown-member:absolutePath) at detekt-rules/src/main/kotlin/OrtPackageNaming.kt:53:45
oss-review-toolkit__ort ORT > OrtSingleLineKDoc: `AutoCorrectable` (psi-mutation) at detekt-rules/src/main/kotlin/OrtSingleLineKDoc.kt:62:81
santimattius__structured-coroutines structured-coroutines > LoopWithoutYield: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/rules/LoopWithoutYieldRule.kt:167:26 via visitForExpression > checkLoop > checksIsActive
santimattius__structured-coroutines structured-coroutines > SharedMutableStateInCoroutine: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/utils/SharedMutableStateHeuristic.kt:37:13 via visitNamedFunction > reportIssues > findSharedMutableAccessIssues
santimattius__structured-coroutines structured-coroutines > SideEffectInMapOperator: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/utils/SideEffectInMapHeuristic.kt:40:17 via visitCallExpression > hasSideEffectBeforeReturn
torlando-tech__columba columba > FabClearance: `MatchResult.groupValues` (regex-captures) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/FabClearanceRule.kt:107:17 via visitCallExpression > hasClearance
torlando-tech__columba columba > NoHardcodedUiString: `unescapedValue` (unknown-member:unescapedValue) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/NoHardcodedUiString.kt:171:69 via visitCallExpression > checkSink
torlando-tech__columba columba > NoRnsFacadeInPythonBackend: `File` (io-env) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/NoRnsFacadeInPythonBackend.kt:59:25
torlando-tech__columba columba > ScrollableAlertDialog: `PsiTreeUtil.findChildOfType` (unknown-member:PsiTreeUtil.findChildOfType) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/ScrollableAlertDialogRule.kt:93:33 via visitCallExpression > calleeName
woocommerce__woocommerce-android CommonRules > StringifyLambdaBearingObjectRule: `@RequiresTypeResolution` (typed) at libs/detektrules/src/main/kotlin/com/woocommerce/android/detektrules/common/StringifyLambdaBearingObjectRule.kt:57:1
woocommerce__woocommerce-android StoreRules > StoreTopAppBarIconButtonUsageRule: `arguments` (unknown-member:arguments) at libs/detektrules/src/main/kotlin/com/woocommerce/android/detektrules/store/StoreTopAppBarIconButtonUsageRule.kt:162:26 via visitCallExpression > isInsideTopAppBarActions > isTopAppBarActions > isPositionalActionsArgument > isUnnamedTrailingArgument
xebia-functional__xef XefRuleSet > JvmInlineAnnotation: `CorrectableCodeSmell.CorrectableCodeSmell` (psi-mutation) at detekt-rules/src/main/kotlin/org/example/detekt/JvmInlineAnnotation.kt:34:9
xebia-functional__xef XefRuleSet > PublicDataClassConstructorWithValueParameters: `try { … }` (try-catch) at detekt-rules/src/main/kotlin/org/example/detekt/PublicDataClassConstructorWithValueParameters.kt:25:5
```

By repo:

| repo | modules | rules | admitted |
|---|---:|---:|---:|
| AChep__keyguard-app | 1 | 5 | 1 |
| Certora__CertoraProver | 1 | 7 | 0 |
| DataDog__dd-sdk-android | 1 | 11 | 0 |
| DavidVentura__offline-translator | 1 | 1 | 1 |
| Faire__faire-detekt-rules | 1 | 36 | 10 |
| Ivy-Apps__detekt-explicit | 1 | 5 | 1 |
| MartinStyk__apk-analyzer | 1 | 20 | 16 |
| MateriiApps__Gloom | 1 | 1 | 0 |
| PrimalHQ__primal-android-app | 1 | 2 | 2 |
| ProtonMail__android-mail | 1 | 1 | 1 |
| ProtonVPN__android-app | 1 | 1 | 0 |
| RBusarow__Dispatch | 1 | 2 | 0 |
| RevenueCat__purchases-android | 1 | 3 | 3 |
| SkyHanniStudios__SkyHanni | 1 | 19 | 5 |
| UnitTestBot__usvm | 1 | 2 | 1 |
| VKCOM__vkid-android-sdk | 1 | 3 | 1 |
| VKCOM__vkompose | 1 | 2 | 0 |
| airbnb__viaduct | 1 | 4 | 1 |
| airwallex__airwallex-payment-android | 1 | 1 | 1 |
| anthropics__anthropic-sdk-java | 1 | 20 | 11 |
| appKODE__detekt-rules-compose | 3 | 34 | 0 |
| aws__aws-toolkit-jetbrains | 1 | 4 | 3 |
| bitwarden__android | 1 | 1 | 1 |
| cashapp__misk | 1 | 1 | 0 |
| corda__corda | 1 | 1 | 1 |
| detekt__detekt-custom-rule-template | 1 | 1 | 1 |
| divkit__divkit | 2 | 2 | 1 |
| element-hq__element-x-android | 1 | 2 | 2 |
| garfiec__Librechat-Mobile | 1 | 4 | 3 |
| getknit__knit | 1 | 2 | 1 |
| greenart7c3__Amber | 1 | 1 | 0 |
| hbmartin__hbmartin-detekt-rules | 1 | 15 | 5 |
| inovait__kotlinova | 1 | 1 | 0 |
| jonapoul__aktual | 1 | 5 | 3 |
| kakao__prevue | 1 | 12 | 2 |
| livekit__client-sdk-android | 1 | 1 | 1 |
| mapbox__mapbox-search-android | 1 | 1 | 1 |
| mozilla-firefox__firefox | 2 | 13 | 10 |
| oss-review-toolkit__ort | 1 | 4 | 0 |
| proto-at-block__bitkey | 1 | 6 | 6 |
| santimattius__structured-coroutines | 1 | 41 | 38 |
| tangem__tangem-app-android | 1 | 1 | 1 |
| torlando-tech__columba | 1 | 12 | 8 |
| typesafegithub__github-workflows-kt | 1 | 1 | 1 |
| woocommerce__woocommerce-android | 1 | 11 | 9 |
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

Every refusal:

```
AChep__keyguard-app keyguard > AndroidIncompatibleListOperation: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/AndroidIncompatibleListOperation.kt:45:5
AChep__keyguard-app keyguard > MutablePersistedFlowTypeSafety: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/MutablePersistedFlowTypeSafety.kt:52:5
AChep__keyguard-app keyguard > MutablePersistedFlowDuplicateKey: `RequiresAnalysisApi` (typed) at detektRules/src/main/kotlin/com/artemchep/keyguard/detekt/MutablePersistedFlowDuplicateKey.kt:37:5
Certora__CertoraProver certora > ImportStdCollections: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/ImportStdCollections.kt:32:1
Certora__CertoraProver certora > MustHaveKSerializable: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/MustHaveKSerializable.kt:27:1
Certora__CertoraProver certora > KSerializableBaseClassRequirements: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/KSerializableBaseClassRequirements.kt:26:1
Certora__CertoraProver certora > SerializableObjectNeedsReadResolve: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/SerializableObjectNeedsReadResolve.kt:29:1
Certora__CertoraProver certora > SerializedPropertyRequirements: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/SerializedPropertyRequirements.kt:32:1
Certora__CertoraProver certora > CVLErrorsNeedDocs: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/CVLErrorsNeedDocs.kt:32:1
Certora__CertoraProver certora > Deprecation: `@RequiresTypeResolution` (typed) at lib/DetektRules/src/main/kotlin/com/certora/detekt/Deprecation.kt:34:1
DataDog__dd-sdk-android datadog > CheckInternal: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/CheckInternal.kt:26:5
DataDog__dd-sdk-android datadog > InvalidStringFormat: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/InvalidStringFormat.kt:41:5
DataDog__dd-sdk-android datadog > PackageNameVisibility: `.isPrivate(…)` (static-dispatch) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PackageNameVisibility.kt:49:42
DataDog__dd-sdk-android datadog > PreferTimeProvider: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/PreferTimeProvider.kt:32:5
DataDog__dd-sdk-android datadog > RequireInternal: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/RequireInternal.kt:26:5
DataDog__dd-sdk-android datadog > ThreadSafety: `RequiresAnalysisApi` (typed) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/ThreadSafety.kt:35:5
DataDog__dd-sdk-android datadog > TodoWithoutTask: `override fun visitComment` (comment-navigation) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/TodoWithoutTask.kt:50:18
DataDog__dd-sdk-android datadog > UnsafeThirdPartyFunctionCall: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/sdk/UnsafeThirdPartyFunctionCall.kt:86:18
DataDog__dd-sdk-android datadog-test-pyramid > ApiUsage: `override fun visitResolvedFunctionCall` (unknown-hook:visitResolvedFunctionCall) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiUsage.kt:59:18
DataDog__dd-sdk-android datadog-test-pyramid > ApiSurface: `File` (io-env) at tools/detekt/src/main/kotlin/com/datadog/tools/detekt/rules/pyramid/ApiSurface.kt:37:9
Faire__faire-detekt-rules FaireRuleSet > AlwaysUseIsTrueOrIsFalse: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/AlwaysUseIsTrueOrIsFalse.kt:58:11
Faire__faire-detekt-rules FaireRuleSet > DoNotAccessVisibleForTesting: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotAccessVisibleForTesting.kt:32:5
Faire__faire-detekt-rules FaireRuleSet > DoNotAssertIsEqualOnTheResultOfSingle: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotAssertIsEqualOnTheResultOfSingle.kt:51:9
Faire__faire-detekt-rules FaireRuleSet > DoNotSplitByRegex: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotSplitByRegex.kt:34:5
Faire__faire-detekt-rules FaireRuleSet > DoNotStaticallyImportObjectFunctions: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotStaticallyImportObjectFunctions.kt:41:5
Faire__faire-detekt-rules FaireRuleSet > DoNotUsePropertyAccessInAssert: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotUsePropertyAccessInAssert.kt:45:11
Faire__faire-detekt-rules FaireRuleSet > DoNotUseHasSizeForEmptyListInAssert: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotUseHasSizeForEmptyListInAssert.kt:56:11
Faire__faire-detekt-rules FaireRuleSet > DoNotUseIsEqualToWhenArgumentIsOne: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotUseIsEqualToWhenArgumentIsOne.kt:55:11
Faire__faire-detekt-rules FaireRuleSet > DoNotUseIsEqualToWhenArgumentIsZero: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotUseIsEqualToWhenArgumentIsZero.kt:55:11
Faire__faire-detekt-rules FaireRuleSet > DoNotUseSingleOnFilter: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/DoNotUseSingleOnFilter.kt:47:9
Faire__faire-detekt-rules FaireRuleSet > DoNotUseSizePropertyInAssert: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/DoNotUseSizePropertyInAssert.kt:49:5
Faire__faire-detekt-rules FaireRuleSet > FilterNotNullOverMapNotNullForFiltering: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/FilterNotNullOverMapNotNullForFiltering.kt:44:11
Faire__faire-detekt-rules FaireRuleSet > NoEmptyLinesInConstructorParameters: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/NoEmptyLinesInConstructorParameters.kt:90:9 via visitPrimaryConstructor > checkConstructorParameters
Faire__faire-detekt-rules FaireRuleSet > NoNonPrivateGlobalVariables: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/NoNonPrivateGlobalVariables.kt:38:11
Faire__faire-detekt-rules FaireRuleSet > PreferIgnoreCase: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/PreferIgnoreCase.kt:47:11
Faire__faire-detekt-rules FaireRuleSet > PreventBannedImports: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/PreventBannedImports.kt:63:13
Faire__faire-detekt-rules FaireRuleSet > ReturnValueOfLetMustBeUsed: `nextSibling` (comment-navigation) at src/main/kotlin/com/faire/detekt/rules/ReturnValueOfLetMustBeUsed.kt:85:21 via visitCallExpression > isSingleLineFunction
Faire__faire-detekt-rules FaireRuleSet > UseEntriesInsteadOfValuesOnEnum: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/UseEntriesInsteadOfValuesOnEnum.kt:29:5
Faire__faire-detekt-rules FaireRuleSet > UseFirstNotNullOf: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/MapNotNullFollowedByFirstRule.kt:37:9 via UseFirstNotNullOf() > MapNotNullFollowedByFirstRule() > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseFirstNotNullOfOrNull: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/MapNotNullFollowedByFirstRule.kt:37:9 via UseFirstNotNullOfOrNull() > MapNotNullFollowedByFirstRule() > visitDotQualifiedExpression
Faire__faire-detekt-rules FaireRuleSet > UseFirstOrNullInsteadOfFind: `RequiresAnalysisApi` (typed) at src/main/kotlin/com/faire/detekt/rules/UseFirstOrNullInsteadOfFind.kt:40:5
Faire__faire-detekt-rules FaireRuleSet > UseMapNotNullInsteadOfFilterNotNull: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseMapNotNullInsteadOfFilterNotNull.kt:50:9
Faire__faire-detekt-rules FaireRuleSet > UseNoneMatchInsteadOfFirstOrNullIsNull: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseNoneMatchInsteadOfFirstOrNullIsNull.kt:70:9
Faire__faire-detekt-rules FaireRuleSet > UseOfCollectionInsteadOfEmptyCollection: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseOfCollectionInsteadOfEmptyCollection.kt:32:9
Faire__faire-detekt-rules FaireRuleSet > UseSetInsteadOfListToSet: `autoCorrect` (psi-mutation) at src/main/kotlin/com/faire/detekt/rules/UseSetInsteadOfListToSet.kt:40:9
Ivy-Apps__detekt-explicit IvyExplicit > DataClassFunctions: `try { … }` (try-catch) at src/main/kotlin/com/github/ivy/explicit/util/Message.kt:17:26 via visitClass > failureMessage > functionSignature
Ivy-Apps__detekt-explicit IvyExplicit > NoImplicitFunctionReturnType: `try { … }` (try-catch) at src/main/kotlin/com/github/ivy/explicit/util/Message.kt:17:26 via visitNamedFunction > failureMessage > functionSignature
MartinStyk__apk-analyzer apkanalyzer > AppFunctionKDocRequired: `docComment` (comment-navigation) at build-logic/detekt-rules/src/main/kotlin/sk/styk/martin/apkanalyzer/detektrules/AppFunctionKDocRequired.kt:27:25 via visitNamedFunction > requireKDoc
ProtonVPN__android-app ProtonVPN > MissingInjectScope: `*INJECT_SCOPE_ANNOTATIONS` (syntax:spread argument) at detekt-custom-rules/src/main/java/com/protonvpn/detektcustomrules/MissingInjectScope.kt:49:44
RBusarow__Dispatch dispatch > AndroidXLifecycleScope: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via visitImportDirective > matches
RBusarow__Dispatch dispatch > HardCodedDispatcher: `inner class Matcher` (syntax:inner class) at dispatch-detekt/src/main/java/dispatch/detekt/rules/HardCodedDispatcher.kt:181:3 via HardCodedDispatcher() > Matcher()
SkyHanniStudios__SkyHanni CompatRules > MinecraftCompat: `analyze` (typed) at detekt/src/main/kotlin/formatting/StorageVarOrVal.kt:67:16 via visitProperty > visitProperty > shouldBeVar
SkyHanniStudios__SkyHanni FormattingRules > CustomAnnotationSpacing: `siblings` (comment-navigation) at detekt/src/main/kotlin/formatting/CustomAnnotationSpacing.kt:20:53
SkyHanniStudios__SkyHanni FormattingRules > CustomCommentSpacing: `override fun visitComment` (comment-navigation) at detekt/src/main/kotlin/formatting/CustomCommentSpacing.kt:13:18
SkyHanniStudios__SkyHanni FormattingRules > StorageVarOrVal: `RequiresAnalysisApi` (typed) at detekt/src/main/kotlin/formatting/StorageVarOrVal.kt:20:41
SkyHanniStudios__SkyHanni ImportRules > CustomImportOrdering: `Path` (io-env) at detekt/src/main/kotlin/SkyHanniRule.kt:60:51 via visitKtFile > reportIssue > absolutePath
SkyHanniStudios__SkyHanni potential-bugs > ImmutableTypesWithExpectedInteriorMutabilityInConfig: `RequiresAnalysisApi` (typed) at detekt/src/main/kotlin/potentialbugs/ImmutableTypesWithExpectedInteriorMutabilityInConfig.kt:19:78
SkyHanniStudios__SkyHanni potential-bugs > StorageNeedsExpose: `Path` (io-env) at detekt/src/main/kotlin/SkyHanniRule.kt:60:51 via visitKtFile > visitKtFile > visitKtFile > reportIssue > absolutePath
SkyHanniStudios__SkyHanni potential-bugs > NonStorageDoesntNeedExpose: `Path` (io-env) at detekt/src/main/kotlin/SkyHanniRule.kt:60:51 via visitKtFile > visitKtFile > visitKtFile > reportIssue > absolutePath
SkyHanniStudios__SkyHanni RepoRules > SkullTexturesUseRepo: `ConcurrentHashMap (concurrency)` (provider) at detekt/src/main/kotlin/repo/RepoPatternContext.kt:9:25 via RepoRuleSetProvider > instance > RepoPatternContext()
SkyHanniStudios__SkyHanni RepoRules > RepoPatternRegexTestFailed: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:20:59
SkyHanniStudios__SkyHanni RepoRules > RepoPatternRegexTestMissing: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:21:60
SkyHanniStudios__SkyHanni RepoRules > RepoPatternUnnamedGroup: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:22:56
SkyHanniStudios__SkyHanni RepoRules > RepoPatternPassesShapeRequirement: `rule factory captures the provider's state` (provider) at detekt/src/main/kotlin/repo/RepoRuleSetProvider.kt:23:66
VKCOM__vkompose vkompose > NonSkippableComposable: `@RequiresTypeResolution` (typed) at rules/detekt/src/main/kotlin/com/vk/detekt/compose/NonSkippableComposable.kt:17:1
VKCOM__vkompose vkompose > ParamsComparedByRef: `@RequiresTypeResolution` (typed) at rules/detekt/src/main/kotlin/com/vk/detekt/compose/ParamsComparedByRef.kt:19:1
airbnb__viaduct viaduct-detekt-rules > ApiStabilityAnnotationRequired: `this::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiStabilityAnnotationRequiredRule.kt:188:93 via visitDeclaration > renderName
airbnb__viaduct viaduct-detekt-rules > ApiAnnotationConflict: `member::class` (reflection) at build-logic/common/src/main/kotlin/detekt/ApiAnnotationConflictRule.kt:41:67 via visitClassOrObject > reportConflict
airbnb__viaduct viaduct-detekt-rules > SingleApiAnnotation: `dcl::class` (reflection) at build-logic/common/src/main/kotlin/detekt/SingleApiAnnotationRule.kt:28:62
anthropics__anthropic-sdk-java anthropic > BuilderNullableSetterMissingOptionalOverload: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/BuilderNullableSetterMissingOptionalOverload.kt:19:1
anthropics__anthropic-sdk-java anthropic > KotlinOnlyTypeInPublicApi: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/KotlinOnlyTypeInPublicApi.kt:28:1
anthropics__anthropic-sdk-java anthropic > NullablePublicReturn: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/NullablePublicReturn.kt:24:1
anthropics__anthropic-sdk-java anthropic > OptionalOrElseNull: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/OptionalOrElseNull.kt:20:1
anthropics__anthropic-sdk-java anthropic > PublicConstructor: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/PublicConstructor.kt:23:1
anthropics__anthropic-sdk-java anthropic > RuntimeExceptionSubclass: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/RuntimeExceptionSubclass.kt:20:1
anthropics__anthropic-sdk-java anthropic > ThrowableSubclassNaming: `@RequiresTypeResolution` (typed) at anthropic-java-detekt-rules/src/main/kotlin/com/anthropic/detekt/ThrowableSubclassNaming.kt:15:1
appKODE__detekt-rules-compose compose > ModifierHeightWithText: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:10:26
appKODE__detekt-rules-compose compose > ReusedModifierInstance: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ReusedModifierInstance.kt:9:1
appKODE__detekt-rules-compose compose > PublicComposablePreview: `PublicComposablePreviewAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/PublicComposablePreview.kt:10:26
appKODE__detekt-rules-compose compose > ComposableEventParameterNaming: `ComposableEventParameterNamingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableEventParameterNaming.kt:10:26
appKODE__detekt-rules-compose compose > UnnecessaryEventHandlerParameter: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryEventHandlerParameter.kt:9:1
appKODE__detekt-rules-compose compose > ComposableParametersOrdering: `ComposableParametersOrderingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableParametersOrdering.kt:18:5
appKODE__detekt-rules-compose compose > ModifierDefaultValue: `ModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierDefaultValue.kt:10:26
appKODE__detekt-rules-compose compose > MissingModifierDefaultValue: `MissingModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/MissingModifierDefaultValue.kt:13:34
appKODE__detekt-rules-compose compose > TopLevelComposableFunctions: `TopLevelComposableFunctionsAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/TopLevelComposableFunctions.kt:17:5
appKODE__detekt-rules-compose compose > ComposableFunctionName: `ComposableFunctionNameAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableFunctionName.kt:10:26
appKODE__detekt-rules-compose compose > ConditionCouldBeLifted: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/ConditionCouldBeLifted.kt:10:1
appKODE__detekt-rules-compose compose > UnnecessaryLayoutWrapper: `UnnecessaryLayoutWrapperAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryLayoutWrapper.kt:10:26
appKODE__detekt-rules-compose compose > StateReadCouldBeLowered: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/StateReadCouldBeLowered.kt:10:1
appKODE__detekt-rules-compose compose > NonImmutableDataClassParameter: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/NonImmutableDataClassParameter.kt:11:1
appKODE__detekt-rules-compose compose > PartiallyUsedViewState: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/PartiallyUsedViewState.kt:11:1
appKODE__detekt-rules-compose compose > UnwrappedValueClassImageModel: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnwrappedValueClassImageModel.kt:10:1
appKODE__detekt-rules-compose compose > UnnecessaryModifierArgument: `@RequiresTypeResolution` (typed) at detekt1/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryModifierArgument.kt:9:1
appKODE__detekt-rules-compose compose > ModifierHeightWithText: `ModifierHeightWithTextAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierHeightWithTextAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierHeightWithText.kt:11:26
appKODE__detekt-rules-compose compose > ReusedModifierInstance: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ReusedModifierInstance.kt:13:94
appKODE__detekt-rules-compose compose > PublicComposablePreview: `PublicComposablePreviewAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.PublicComposablePreviewAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/PublicComposablePreview.kt:11:26
appKODE__detekt-rules-compose compose > ComposableEventParameterNaming: `ComposableEventParameterNamingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableEventParameterNamingAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableEventParameterNaming.kt:11:26
appKODE__detekt-rules-compose compose > UnnecessaryEventHandlerParameter: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryEventHandlerParameter.kt:11:68
appKODE__detekt-rules-compose compose > ComposableParametersOrdering: `ComposableParametersOrderingAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableParametersOrderingAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableParametersOrdering.kt:19:5
appKODE__detekt-rules-compose compose > ModifierDefaultValue: `ModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ModifierDefaultValueAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ModifierDefaultValue.kt:11:26
appKODE__detekt-rules-compose compose > MissingModifierDefaultValue: `MissingModifierDefaultValueAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.MissingModifierDefaultValueAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/MissingModifierDefaultValue.kt:14:34
appKODE__detekt-rules-compose compose > TopLevelComposableFunctions: `TopLevelComposableFunctionsAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.TopLevelComposableFunctionsAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/TopLevelComposableFunctions.kt:18:5
appKODE__detekt-rules-compose compose > ComposableFunctionName: `ComposableFunctionNameAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.ComposableFunctionNameAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ComposableFunctionName.kt:11:26
appKODE__detekt-rules-compose compose > ConditionCouldBeLifted: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/ConditionCouldBeLifted.kt:14:69
appKODE__detekt-rules-compose compose > UnnecessaryLayoutWrapper: `UnnecessaryLayoutWrapperAnalyzer (another module)` (unknown-class:ru.kode.detekt.rule.compose.shared.analyzer.UnnecessaryLayoutWrapperAnalyzer) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryLayoutWrapper.kt:11:26
appKODE__detekt-rules-compose compose > StateReadCouldBeLowered: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/StateReadCouldBeLowered.kt:14:83
appKODE__detekt-rules-compose compose > NonImmutableDataClassParameter: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/NonImmutableDataClassParameter.kt:14:3
appKODE__detekt-rules-compose compose > PartiallyUsedViewState: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/PartiallyUsedViewState.kt:14:3
appKODE__detekt-rules-compose compose > UnwrappedValueClassImageModel: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnwrappedValueClassImageModel.kt:13:3
appKODE__detekt-rules-compose compose > UnnecessaryModifierArgument: `RequiresAnalysisApi` (typed) at detekt2/src/main/kotlin/ru/kode/detekt/rule/compose/UnnecessaryModifierArgument.kt:14:3
aws__aws-toolkit-jetbrains CustomDetektRules > LazyLog: `RequiresAnalysisApi` (typed) at detekt-rules/src/software/aws/toolkits/gradle/detekt/rules/LazyLogRule.kt:22:5
cashapp__misk detektive > AnnotatePublicApisWithJvmOverloads: `RequiresAnalysisApi` (typed) at detektive/src/main/kotlin/cash/detektive/javacompat/AnnotatePublicApisWithJvmOverloads.kt:30:3
divkit__divkit divkit > deprecated-api: `@RequiresTypeResolution` (typed) at json-builder/kotlin/lint-rules/src/main/kotlin/com/yandex/divkit/detekt/rule/DeprecatedApiRule.kt:34:1
garfiec__Librechat-Mobile librechat > AccountScopedDao: `HashMap` (hash-order) at detekt-rules/src/main/kotlin/com/garfiec/librechat/detekt/AccountScopedDaoRule.kt:166:33
greenart7c3__Amber amber > NoComments: `URI` (io-env) at tools/detekt-rules/src/main/kotlin/com/greenart7c3/nostrsigner/tools/detekt/NoComments.kt:19:9
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidFirstOrLastOnList: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidFirstOrLastOnList.kt:43:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidMutableCollections: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidMutableCollections.kt:67:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > AvoidToIntOrThrowingConversions: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/AvoidToIntOrThrowingConversions.kt:35:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > MutableTypeShouldBePrivate: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/MutableTypeShouldBePrivate.kt:55:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoCallbacksInFunctions: `parameters` (unknown-member:parameters) at src/main/kotlin/me/haroldmartin/detektrules/NoCallbacksInFunctions.kt:82:39 via visitNamedFunction > get functionTypeParameters
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoDeferredResultInPublicApi: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/NoDeferredResultInPublicApi.kt:33:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > NoUncheckedIndexing: `@RequiresTypeResolution` (typed) at src/main/kotlin/me/haroldmartin/detektrules/NoUncheckedIndexing.kt:43:1
hbmartin__hbmartin-detekt-rules HbmartinRuleSet > WhenBranchSingleLineOrBraces: `nextSibling` (comment-navigation) at src/main/kotlin/me/haroldmartin/detektrules/WhenBranchSingleLineOrBraces.kt:44:29
inovait__kotlinova kotlinovanavigation > NavigationSerializable: `RequiresAnalysisApi` (typed) at navigation/navigation-detekt/src/main/java/si/inova/kotlinova/navigation/detekt/NavigationSerializable.kt:38:4
jonapoul__aktual aktual > InvalidComposeLazyKey: `RequiresAnalysisApi` (typed) at detekt-rules/src/main/kotlin/aktual/detekt/rules/InvalidComposeLazyKey.kt:21:3
jonapoul__aktual aktual > RedundantQualifier: `RequiresAnalysisApi` (typed) at detekt-rules/src/main/kotlin/aktual/detekt/rules/RedundantQualifier.kt:116:3
kakao__prevue prevue > BlockingFuture: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/BlockingFuture.kt:16:88
kakao__prevue prevue > IgnoredRename: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/IgnoredRename.kt:13:68
kakao__prevue prevue > DiscardedCatchingResult: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/DiscardedCatchingResult.kt:19:84
kakao__prevue prevue > SynchronizedThis: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/SynchronizedThis.kt:14:80
kakao__prevue prevue > FormatWithoutLocale: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/FormatWithoutLocale.kt:18:76
kakao__prevue prevue > UndocumentedEmptyCatch: `nextLeaf` (comment-navigation) at tools/lint/rules/src/main/kotlin/prevue/lint/UndocumentedEmptyCatch.kt:24:32 via visitCatchSection > hasSameLineComment
kakao__prevue prevue > InjectedDefault: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/InjectedDefault.kt:20:5
kakao__prevue prevue > DirectDispatchers: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/DirectDispatchers.kt:16:83
kakao__prevue prevue > ThreadDevice: `RequiresAnalysisApi` (typed) at tools/lint/rules/src/main/kotlin/prevue/lint/ThreadDevice.kt:17:5
oss-review-toolkit__ort ORT > OrtEmptyLineAfterBlock: `allChildren` (comment-navigation) at detekt-rules/src/main/kotlin/OrtEmptyLineAfterBlock.kt:75:5 via visitBlockExpression > checkExpression > hasNewLine
oss-review-toolkit__ort ORT > OrtImportOrder: `AutoCorrectable` (psi-mutation) at detekt-rules/src/main/kotlin/OrtImportOrder.kt:46:79
oss-review-toolkit__ort ORT > OrtPackageNaming: `File` (io-env) at detekt-rules/src/main/kotlin/OrtPackageNaming.kt:68:73
oss-review-toolkit__ort ORT > OrtSingleLineKDoc: `AutoCorrectable` (psi-mutation) at detekt-rules/src/main/kotlin/OrtSingleLineKDoc.kt:62:81
santimattius__structured-coroutines structured-coroutines > LoopWithoutYield: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/rules/LoopWithoutYieldRule.kt:167:26 via visitForExpression > checkLoop > checksIsActive
santimattius__structured-coroutines structured-coroutines > SharedMutableStateInCoroutine: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/utils/SharedMutableStateHeuristic.kt:37:13 via visitNamedFunction > reportIssues > findSharedMutableAccessIssues
santimattius__structured-coroutines structured-coroutines > SideEffectInMapOperator: `object : visitor` (nested-visitor) at detekt-rules/src/main/kotlin/io/github/santimattius/structured/detekt/utils/SideEffectInMapHeuristic.kt:40:17 via visitCallExpression > hasSideEffectBeforeReturn
torlando-tech__columba columba > FabClearance: `groupValues` (regex-captures) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/FabClearanceRule.kt:107:17 via visitCallExpression > hasClearance
torlando-tech__columba columba > NoRnsFacadeInPythonBackend: `File` (io-env) at detekt-rules/src/main/kotlin/network/columba/app/detekt/rules/NoRnsFacadeInPythonBackend.kt:59:25
woocommerce__woocommerce-android CommonRules > StringifyLambdaBearingObjectRule: `@RequiresTypeResolution` (typed) at libs/detektrules/src/main/kotlin/com/woocommerce/android/detektrules/common/StringifyLambdaBearingObjectRule.kt:57:1
xebia-functional__xef XefRuleSet > PublicDataClassConstructorWithValueParameters: `try { … }` (try-catch) at detekt-rules/src/main/kotlin/org/example/detekt/PublicDataClassConstructorWithValueParameters.kt:25:5
```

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

