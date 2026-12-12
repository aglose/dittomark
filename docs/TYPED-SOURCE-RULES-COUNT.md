# Typed source rules: corpus count of 69 typed rules out of 325

A typed source rule here means a project's custom detekt rule that greenlight would interpret from Kotlin source but that needs type resolution. Greenlight refuses all of them today.

**Bottom line.** Every one of the 69 needs real resolution; none is secretly syntactic. All but one also need library (classpath) types. A first version covering declared types plus references (the "declared + references" tier) would admit **23 of 69 rules (7.1% of the corpus)**, and **14** of those have nothing else that would block them. It almost certainly covers the adopter's two Boolean rules, but their source is unseen, so that is an inference.

Abbreviations used throughout:
- **Tiers:** decl = declared_only, dpr = declared_plus_references, call = call_resolution, expr = expression_types, beyond = beyond_resolver.
- **Questions:** decl = declared_type, ref = reference_resolution, call = call_resolution, expr = expression_type, sub = supertypes_subtyping, null = nullability, ann = symbol_annotations, mod = symbol_modifiers_visibility, mem = class_members_of_type, targ = type_arguments, flow = smart_cast_dataflow, diag = diagnostics, oth = other.
- **K1 / K2:** K1 is the detekt 1.x `bindingContext` API; K2 is the Analysis API (`analyze {}`) used by detekt 2.x.

"Distinct" collapses appKODE's `detekt1/` and `detekt2/` copies of the same 8 rules, giving 61 rules. The two copies of each rule were classified in the same tier every time:
- 4 in call: ReusedModifierInstance, ConditionCouldBeLifted, PartiallyUsedViewState, UnnecessaryModifierArgument.
- 3 in expr: UnnecessaryEventHandlerParameter, StateReadCouldBeLowered, UnwrappedValueClassImageModel.
- 1 in dpr: NonImmutableDataClassParameter.

## 1. Headline: rules admitted at each cumulative tier

| Cumulative tier | Tier alone (69) | Admitted, of 69 | Share of 325 | Admitted, of 61 distinct | Share of 325 | Still blocked by something else (cumulative, of 69) | Admitted with no other blocker (69 / distinct) |
|---|---|---|---|---|---|---|---|
| declared_only | 3 | **3** | 0.9% | 3 | 0.9% | 1 | 2 / 2 |
| + references | 20 | **23** | 7.1% | 22 | 6.8% | 9 (+8) | 14 / 14 |
| + call resolution | 24 | **47** | 14.5% | 42 | 12.9% | 28 (+19) | 19 / 19 |
| + expression types | 15 | **62** | 19.1% | 54 | 16.6% | 40 (+12) | 22 / 22 |
| beyond_resolver (never) | 7 | (69 = 21.2% typed) | — | 61 | — | 7 of 7 | 0 |

- **Other blockers by tier** (non-empty `other_blockers`, tier alone): decl 1/3, dpr 8/20, call 19/24, expr 12/15, beyond 7/7. That is 47 of 69 in total.
  - All 16 appKODE rows have one, mostly the shared-module `ComposeSemantic` indirection, so the clean counts are the same with and without the duplicates.
  - appKODE d2 UnnecessaryEventHandlerParameter's entry is "none significant". Counting it as clean makes the expr cumulative clean count 23.
- **Not all listed blockers would really stop a rule.** Many are structural notes the interpreter likely handles: KaSession extension helpers, `return@analyze`, config regexes, shared-module interfaces.
- **The ones that would refuse a rule or make it over-report, even with types solved:**
  - **decl:** none. NullablePublicReturn only needs `DescriptorRenderer` type rendering in its message.
  - **dpr:**
    - AnnotatePublicApisWithJvmOverloads: autocorrect via `modifiedText`, plus a custom `@Suppress` walk.
    - MutableTypeShouldBePrivate: needs effective visibility, which the resolver does not compute.
    - Uncertain: SerializableObjectNeedsReadResolve (descriptor-to-PSI navigation) and ImmutableTypes…InConfig (a context-parameter helper).
  - **call:**
    - AndroidIncompatibleListOperation: reports UNVERIFIED whenever resolution fails.
    - ImportStdCollections: `JvmDescriptorMangler` signatures.
    - IgnoredRename and DiscardedCatchingResult: `isUsedAsExpression`.
    - AvoidToInt…, AvoidFirstOrLast… and AndroidIncompatibleListOperation: resolving callable references, which the resolver cannot do.
    - d1 UnnecessaryModifierArgument: `DataFlowValueFactoryImpl`.
    - Both UnnecessaryModifierArgument copies: read another file's parameter default as PSI.
  - **expr:**
    - MutablePersistedFlowTypeSafety: reports on error types.
    - UseFirstOrNullInsteadOfFind: `AutoCorrectRule`.
    - d1 StateReadCouldBeLowered and d1 UnwrappedValueClassImageModel: `DataFlowValueFactoryImpl` / `EXPRESSION_TYPE_INFO`, which the planned allowlist keeps refused unless it is shimmed onto `flow_type`.
- **API generation by tier (K1 / K2):** decl 3/0, dpr 11/9, call 9/15, expr 5/10, beyond 4/3. Overall 32 K1 and 37 K2, so any tier past declared_only needs shims for both APIs.

## 2. Resolver support by tier

| Tier | Support | What exists | Main gap |
|---|---|---|---|
| declared_only | **Supported** | `type_of_ref`, `proj_sig`, `local_type`, `resolve_text`; facade `type_of_ref`; builtins such as `kotlin.Boolean` resolve without a classpath | The facade has no "declaration to its type" call (`DECLARATION_TO_DESCRIPTOR.returnType`, including inferred types). Type rendering does not match `DescriptorRenderer`. No decision yet on platform types (`T!`). Library names are `Why::Library` without a classpath, even with an explicit import. |
| + references | **Supported** (internal), partly in the facade | `lin`/`class_is_subtype_of`, `class_annotations`, `resolve_value`/`qualifier`, `stub::flag` and `class_flags`, `members(t, name)` | Reference resolution and modifiers are not in the facade. No effective visibility. Getting the full supertype fq list requires `Lin.complete`, which needs a classpath (even `kotlin.Any` is missing without one). Project annotation argument values are thin. |
| + call resolution | **Supported**, with limits | `call_cands`, `callees_of`, `resolves_to`, `param_at`/`arg_shape` | Overloads can stay plural (`Why::Overload`). Callable references give unknown. No `isUsedAsExpression` / `USED_AS_EXPRESSION`. Argument-to-parameter mapping is crate-internal. Fake-override original and Java-origin handling is weak. Enum `values`/`entries` are missing from metadata (UseEntriesInsteadOfValuesOnEnum needs them). |
| + expression types | **Supported** (subset) | `type_of`, `flow_type` (smart casts), `lambda_result`/`lambda_sig`, `infer_env` | Lambdas, callable references and object literals give unknown. Generic inference is local only; InvalidComposeLazyKey needs `it` inferred through a library generic `items(...)`. No general variance-aware subtyping. No sealed-subclass enumeration (StringifyLambdaBearingObjectRule needs it). |
| beyond_resolver | **No** | — | No constant evaluator (`evaluate()`, `ConstantExpressionEvaluator`), no diagnostics or call-candidate diagnostics, no CFG/pseudocode, no Compose stability inference, no JVM mangler, no scope-context enumeration. |

## 3. Most common API calls (equivalents grouped, counted from the `calls` lists, ±1)

| Pattern (K2 form / K1 form) | Rules |
|---|---|
| Resolve a call to its callee: `resolveToCall()?.successfulFunctionCallOrNull()` / `singleFunctionCallOrNull()` / `getResolvedCall(bindingContext)` / `REFERENCE_TARGET` on the callee | **35** (22 K2 + 13 K1; 36 if ThreadDevice's unread helper counts) |
| Supertype check: `isSubtypeOf`, `allSupertypes`, `directSupertypes`, `isSubClassOf` / `getAllSuperClassifiers`, `getAllSuperclassesWithoutAny`, `getSuperClassNotAny`, `supertypes()` | ~27 |
| Class kind and modifiers: `classKind`, `modality`, `isData`, `isInline`/`isValue`, `isConst`, `visibility`, `isInline`/`noinline`/`crossinline` | ~25 |
| Expression type: `expressionType` / `getType(bindingContext)` | 20 (both UnnecessaryModifierArgument copies apply it only to the bare name `Modifier`) |
| Callee fq name: `callableId?.asSingleFqName()` / `resultingDescriptor.fqNameSafe` (plus name + `containingPackage` + receiver type) | ~18 |
| Argument-to-parameter mapping: `valueArgumentMapping`, `argumentMapping` / `resolvedCall.valueArguments`, `getParameterForArgument` | ~15 |
| Declaration to symbol: `element.symbol`, `classSymbol`, `property.returnType` / `DECLARATION_TO_DESCRIPTOR`, `BindingContext.CLASS`, `VARIABLE`, `VALUE_PARAMETER` | 14 |
| Symbol annotation fq names: `annotations.classIds` / `annotations.hasAnnotation`/`findAnnotation`/`fqName` (3 also read argument values) | 14 |
| Type reference to type: `typeReference.type` / `BindingContext.TYPE[typeRef]`, `getAbbreviatedTypeOrType` | 12 |
| Reference to symbol: `mainReference.resolveToSymbol()` / `REFERENCE_TARGET` on non-callee references | 12 |
| `bindingContext == BindingContext.EMPTY` guard (must evaluate false) | 8 |
| Fake override / overridden symbols: `fakeOverrideOriginal`, `allOverriddenSymbols`, `overriddenTreeAsSequence` | 8 |
| Nullability: `isMarkedNullable`, `withNullability`, `isNullable` | ~7 |
| Member scope: `memberScope`, `staticMemberScope`, `getContributedFunctions` | 4 |
| Constant evaluation: `evaluate()` / `ConstantExpressionEvaluator` | 3 (all beyond) |
| `DataFlowValueFactoryImpl` (all d1 appKODE) / `isUsedAsExpression` / callable-reference resolution | 3 / 3 / 3 |
| Error-type checks (`isError`, `KaErrorType`) | 4; in 3 of them (the two MutablePersistedFlow rules, plus a related check in InvalidStringFormat) a failure leads to a report |

## 4. Rules marked typed that need no types

**None.** All 69 ask at least one real resolution question.
- The closest to cheap is misk's AnnotatePublicApisWithJvmOverloads, the only rule with lib = false: explicit imports settle its annotation class IDs. But it is blocked by autocorrect.
- BuilderNullableSetter…, KotlinOnlyTypeInPublicApi, NoDeferredResultInPublicApi and DirectDispatchers only need the fq name of a written type or name. Greenlight's resolver still returns unknown for library names without a classpath, so even these need a model.

## 5. Dependence on library types

- **68 of 69** (60 of 61 distinct) need classpath types. The exception is misk.
- In practice a typed source rule only gives answers when there is a model or classpath:
  - Without one, most lineages are incomplete (`any_missing`) and library names resolve to `Why::Library`.
  - With "unknown aborts the run", that is safe: the rule goes silent, but nothing is over-reported.
- One exception matters for the adopter: questions about builtins (`kotlin.Boolean`/`String`/`Int`, literal types) are answered without a classpath.

## 6. Recommendation

**Narrowest version worth building: declared_only plus declared_plus_references.**
- Admits 23 of 69 rules (22 distinct), 7.1% of the 325-rule corpus. 14 are clean of other blockers (4.3%).
- declared_only alone admits 3 rules (0.9%), all from one repo (anthropic). Most of the cost is fixed plumbing, and the extra intrinsics for references mostly exist already. Stopping at declared_only would pay nearly the full plumbing cost for about one-seventh of the result.

**What it needs from the resolver.**
1. **Plumbing:**
   - Add `SourceRule::sem_file` and an optional `&mut dyn Resolver` in `FileCx`.
   - Map interpreter nodes through `k_node` to resolver nodes.
   - Set `any_custom_sem` for typed source rules.
   - Make unknown values abort the rule run (`Stop::unsupported`) instead of returning `null`.
2. **Facade additions:**
   - Declaration to type, including inferred types (`proj_sig`/`local_type`).
   - Declaration and class modifiers (flags).
   - Reference to symbol (`resolve_value`).
   - Transitive superclass fq list with a completeness flag (`lin`).
   - Annotation fq names, plus argument values for the 3 rules that read them.
3. **Shims for both APIs:**
   - K1 (14 rules in these tiers): `BindingContext.TYPE` / `DECLARATION_TO_DESCRIPTOR` / `CLASS` / `VARIABLE` / `VALUE_PARAMETER`, `REFERENCE_TARGET` (for class references), `fqNameSafe`/`fqNameOrNull`, `getAllSuperClassifiers`, `kind`/`modality`/`isData`, `annotations`, `isMarkedNullable`, and `EMPTY` that evaluates false.
   - K2 (9 rules): `analyze {}`, `returnType`, `typeReference.type`, `classId`, `expandedSymbol`, `classKind`, `isSubClassOf`/`findClass`, `allSupertypes`, `annotations.classIds`, `visibility`, `mainReference.resolveToSymbol()`.
4. **Decisions still needed:**
   - Whether platform types count as nullable or are refused.
   - Matching `DescriptorRenderer.SHORT_NAMES_IN_TYPES` text, for NullablePublicReturn's message.

**Next step after that: callee identity**, meaning call resolution plus the callee's fq name. It is the most common pattern (35 rules resolve a call, about 18 compare the callee fq name) and maps directly onto `resolves_to`. Adding the call tier brings the cumulative total to 47 (19 clean).

**Adopter's rules (inferred, source unseen).**
- BooleanParameterNaming and BooleanConstantNaming most likely ask "is the declared type of this parameter or constant `kotlin.Boolean`". That is declared_only and is covered, and `kotlin.Boolean` resolves without a classpath.
- Risk: BooleanConstantNaming may handle `const val X = true` with no written type, through `getType` on the initializer or the descriptor's inferred type. The resolver supports literal types and `local_type`, but the shim must expose them, which strictly speaking crosses into expression typing of literals.
- If either rule uses `KotlinBuiltIns.isBoolean` or `fqNameOrNull()`, those need shims too.

**Uncertainty.**
- 8 rows are medium confidence: AndroidIncompatibleListOperation, ImportStdCollections, InvalidStringFormat, StorageVarOrVal, NonSkippableComposable, ParamsComparedByRef, d1 UnnecessaryEventHandlerParameter, ThreadDevice.
- The two readers disagreed on 14 rows before adjudication.
- Rows whose tier could move:
  - BuilderNullableSetter… and KotlinOnlyTypeInPublicApi could be dpr, as one reader argued. Then declared_only falls to 1, but the v1 total is unchanged.
  - StorageVarOrVal could need expr if config properties are untyped. Then v1 falls to 22.
  - The two UnnecessaryModifierArgument copies could be expr; this does not change any cumulative total through expr.
  - The VK rules depend on a module that was not read.
- The "clean" counts take `other_blockers` at face value. The untyped half of each rule may still hit separate interpreter refusals.

## 7. Appendix

| # | Rule | Repo | Tier | Questions | Lib | Other blockers | Conf |
|---|---|---|---|---|---|---|---|
| 1 | AndroidIncompatibleListOperation | AChep | call | call,mod,sub,mem,oth | Y | Reports UNVERIFIED on failed resolution; JDK 21 List members; fake overrides; callable refs | med |
| 2 | MutablePersistedFlowTypeSafety | AChep | expr | call,targ,sub,null,expr,ref,mod,mem | Y | Reports on error types; qualified type rendering; resolves lambda last statement; import-alias prefilter | high |
| 3 | MutablePersistedFlowDuplicateKey | AChep | beyond | call,sub,targ,expr,oth,diag | Y | `evaluate()` folding; "Unable to verify" findings; inferred type args; type rendering | high |
| 4 | ImportStdCollections | Certora | call | call,ref,mod,mem,decl,oth | Y | JvmDescriptorMangler; package member-scope enumeration; state cached across files; PackageQualifier | med |
| 5 | MustHaveKSerializable | Certora | dpr | decl,ref,sub,ann,mod | Y | — | high |
| 6 | KSerializableBaseClassRequirements | Certora | dpr | decl,ann,sub,mod,ref | Y | — | high |
| 7 | SerializableObjectNeedsReadResolve | Certora | dpr | sub,ref,decl,mem,targ,mod | Y | Nested anonymous visitor; descriptor to PSI; member-scope lookup | high |
| 8 | SerializedPropertyRequirements | Certora | dpr | decl,sub,ann,mod,targ,ref,mem | Y | Type-argument recursion; type-parameter annotations | high |
| 9 | CVLErrorsNeedDocs | Certora | dpr | ref,sub,ann,mod | Y | — | high |
| 10 | Deprecation | Certora | call | call,ref,ann | Y | — | high |
| 11 | CheckInternal | DataDog | call | call | Y | KaSession extension helper (structural) | high |
| 12 | InvalidStringFormat | DataDog | beyond | call,expr,ref,decl,null,targ,sub,flow,oth | Y | `evaluate()`; "unable to detect" finding; println; type-string rendering | med |
| 13 | PreferTimeProvider | DataDog | call | call | Y | Config regex; per-file mutable state; destructured Pair | high |
| 14 | RequireInternal | DataDog | call | call | Y | KaSession extension helper (structural) | high |
| 15 | ThreadSafety | DataDog | call | call,ann,expr,ref,targ | Y | Stack across visits; println; name fallback when unresolved | high |
| 16 | DoNotAccessVisibleForTesting | Faire | dpr | ref,ann,oth | Y | — | high |
| 17 | DoNotSplitByRegex | Faire | call | call,expr,targ | Y | — | high |
| 18 | DoNotStaticallyImportObjectFunctions | Faire | dpr | ref,mod,mem,oth | Y | Java `staticMemberScope` | high |
| 19 | DoNotUseSizePropertyInAssert | Faire | expr | expr,sub,call | Y | `return@analyze` (structural) | high |
| 20 | UseEntriesInsteadOfValuesOnEnum | Faire | call | call,mod | Y | — (needs synthetic `values()`) | high |
| 21 | UseFirstOrNullInsteadOfFind | Faire | expr | expr,sub | Y | AutoCorrectRule autocorrect | high |
| 22 | StorageVarOrVal | SkyHanni | dpr | decl,ref,mod | Y | — (inferred type if untyped) | med |
| 23 | ImmutableTypesWithExpectedInteriorMutabilityInConfig | SkyHanni | dpr | decl,sub,targ,ref | Y | Context-parameter helper; recursive helper; `visit(KtFile)` | high |
| 24 | NonSkippableComposable | VKCOM | beyond | decl,sub,ann,targ,oth | Y | Compose stability inference in an unread module | med |
| 25 | ParamsComparedByRef | VKCOM | beyond | oth,decl,targ,sub,diag | Y | Same | med |
| 26 | BuilderNullableSetterMissingOptionalOverload | anthropic | decl | decl | Y | — | high |
| 27 | KotlinOnlyTypeInPublicApi | anthropic | decl | decl,targ | Y | — | high |
| 28 | NullablePublicReturn | anthropic | decl | decl,null | Y | DescriptorRenderer text in message | high |
| 29 | OptionalOrElseNull | anthropic | expr | expr | Y | — | high |
| 30 | PublicConstructor | anthropic | dpr | sub,ref | Y | — | high |
| 31 | RuntimeExceptionSubclass | anthropic | dpr | sub,ref | Y | — | high |
| 32 | ThrowableSubclassNaming | anthropic | dpr | sub,decl | Y | — | high |
| 33 | ReusedModifierInstance (d1) | appKODE | call | call,decl | Y | Shared-module indirection | high |
| 34 | UnnecessaryEventHandlerParameter (d1) | appKODE | expr | ref,expr,sub,mod,mem | Y | Shared module; nested visitor; PSI fallback | med |
| 35 | ConditionCouldBeLifted (d1) | appKODE | call | call,ann,decl,mod,null,oth | Y | Shared module; nested visitor | high |
| 36 | StateReadCouldBeLowered (d1) | appKODE | expr | expr,sub,flow,call,ann,mod,null | Y | DataFlowValueFactoryImpl / EXPRESSION_TYPE_INFO | high |
| 37 | NonImmutableDataClassParameter (d1) | appKODE | dpr | ref,decl,ann,mod,targ | Y | Shared module; @StabilityInferred argument | high |
| 38 | PartiallyUsedViewState (d1) | appKODE | call | decl,ref,mem,mod,sub,call | Y | Shared module; enumerates all properties | high |
| 39 | UnwrappedValueClassImageModel (d1) | appKODE | expr | call,expr,flow,mod,mem,ref | Y | DataFlowValueFactoryImpl; shared module | high |
| 40 | UnnecessaryModifierArgument (d1) | appKODE | call | call,ref,sub,decl,expr | Y | Another file's parameter default as PSI; DataFlowValueFactoryImpl | high |
| 41 | ReusedModifierInstance (d2) | appKODE | call | call,decl | Y | Shared module; nested visitors | high |
| 42 | UnnecessaryEventHandlerParameter (d2) | appKODE | expr | ref,expr,sub,mod,oth | Y | "None significant" | high |
| 43 | ConditionCouldBeLifted (d2) | appKODE | call | call,ann,decl,null,mod,targ | Y | Shared module; nested visitor | high |
| 44 | StateReadCouldBeLowered (d2) | appKODE | expr | expr,sub,call,ann,mod,null,targ,decl | Y | Shared module | high |
| 45 | NonImmutableDataClassParameter (d2) | appKODE | dpr | decl,ref,ann,mod,targ | Y | Shared module; annotation constant argument | high |
| 46 | PartiallyUsedViewState (d2) | appKODE | call | decl,mem,mod,call,ref,targ | Y | Shared module; enumerates all properties | high |
| 47 | UnwrappedValueClassImageModel (d2) | appKODE | expr | call,expr,mod,ref | Y | Argument mapping; fakeOverrideOriginal | high |
| 48 | UnnecessaryModifierArgument (d2) | appKODE | call | call,ref,expr,sub,oth | Y | Another file's parameter default as PSI | high |
| 49 | LazyLog | aws | expr | expr,ref | Y | Flexible (platform) type unwrapping | high |
| 50 | AnnotatePublicApisWithJvmOverloads | misk | dpr | ann,mod,ref | **N** | Autocorrect via `modifiedText`; custom @Suppress walk | high |
| 51 | deprecated-api | divkit | call | ref,call,ann | Y | Manual double visit | high |
| 52 | AvoidFirstOrLastOnList | hbmartin | call | call,ref,sub,mod | Y | — (resolves callable references) | high |
| 53 | AvoidMutableCollections | hbmartin | beyond | decl,expr,call,ref,sub,targ,flow,mem,mod,oth | Y | Compiler pseudocode CFG; reaching writes; USED_AS_EXPRESSION; type `toString` | high |
| 54 | AvoidToIntOrThrowingConversions | hbmartin | call | call,mod,decl | Y | Callable-reference resolution; config | high |
| 55 | MutableTypeShouldBePrivate | hbmartin | dpr | decl,sub,mod,ref,mem,oth | Y | Effective visibility; overridden tree; typealias abbreviation | high |
| 56 | NoDeferredResultInPublicApi | hbmartin | dpr | decl,ref,mod | Y | — | high |
| 57 | NoUncheckedIndexing | hbmartin | beyond | call,sub,ref,oth,mod | Y | ConstantExpressionEvaluator; INDEXED_LVALUE slices; `getter.isDefault` | high |
| 58 | NavigationSerializable | inovait | dpr | ref,sub | Y | — | high |
| 59 | InvalidComposeLazyKey | jonapoul | expr | expr,ref,mod,targ | Y | — (lambda `it` from a library generic) | high |
| 60 | RedundantQualifier | jonapoul | beyond | expr,call,ref,sub,targ,mod,mem,decl,diag,oth | Y | Language-feature gate; scope enumeration; candidate diagnostics; expected types | high |
| 61 | BlockingFuture | kakao | expr | decl,expr,sub | Y | — | high |
| 62 | IgnoredRename | kakao | call | call,oth | Y | — (uses `isUsedAsExpression`) | high |
| 63 | DiscardedCatchingResult | kakao | call | call,ref,oth | Y | `isUsedAsExpression`; import-alias PSI | high |
| 64 | SynchronizedThis | kakao | call | call | Y | Helper in another file | high |
| 65 | FormatWithoutLocale | kakao | call | call,decl,null,mem | Y | Text regex (not a blocker) | high |
| 66 | InjectedDefault | kakao | dpr | ref,ann | Y | — | high |
| 67 | DirectDispatchers | kakao | dpr | ref | Y | — | high |
| 68 | ThreadDevice | kakao | expr | ref,decl,expr,call | Y | `functionName` helper unread | med |
| 69 | StringifyLambdaBearingObjectRule | woocommerce | expr | expr,decl,ref,sub,mod,mem,targ | Y | Sealed-subclass enumeration with PSI fallback; descriptor to PSI | high |