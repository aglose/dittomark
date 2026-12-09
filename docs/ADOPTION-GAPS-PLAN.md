# Adoption Gaps Plan: Multi-Composite CI Replacement

Actionable engineering plan closing the remaining gaps for replacing `ktlintCheck`, `Detekt` (with type resolution), and Android `Lint` in large, multi-composite Android/Kotlin monorepos.

---

## Batch 1 — Correctness, Parity Tooling & Doc Hygiene (Current)

Immediate fixes that unblock accurate shadow-mode verification and eliminate known false positives and stale documentation.

- [x] **1.1 Fix `greenlight parity` model loading & multi-report globs (`src/cli.rs`)**
  - Load `.greenlight/model` *before* `Engine::new(cfg)` in `cmd_parity` (matching `cmd_check`), so model-exported `android.lint {}`, `vectorDrawables`, custom `sourceSets`, and `detekt` configs/excludes take effect during parity runs.
  - Honor `--require-model` in `cmd_parity` (exit 2 when the model is missing/stale).
  - Make `--detekt-report`, `--lint-report`, and `--ktlint-report` repeatable and accept glob patterns (e.g. `**/build/reports/detekt/debug.xml`, `**/build/reports/ktlint/**/*.xml`), failing cleanly if a glob matches zero files so typos never look like "0 missed".
  - Add integration tests verifying model-backed parity, `--require-model`, repeatable flags, and globs.
- [x] **1.2 Fix `RtlEnabled` merged-manifest false positives in Gradle builds (`src/rules/lint/rtl.rs`)**
  - Match `RtlDetector` (`afterCheckRootProject` + `getMergedManifestRtlSetting`): in Gradle multi-module builds, evaluate `RtlEnabled` per main project (`mains(p, file)`), inspect merged manifests (main module, transitive `project_deps`, and `.greenlight/model` external AAR manifests), require an `<application>` element in the merged manifest, never report `RtlEnabled` on library manifests when covered by an app (or when an app exists in the build), and apply `android:supportsRtl="false"` per main project.
  - Keep command-line (non-Gradle) layout behavior byte-exact on all 21 `tests/fixtures/lint/rtl/` fixtures.
  - Add multi-module Gradle unit/integration tests covering app+library, AAR manifest, `supportsRtl="false"`, and library-without-`<application>` cases.
- [x] **1.3 Clean up stale docs (`docs/PLAN.md`, `docs/CI-PARITY-PLAN.md`, `docs/KNOWN-GAPS.md`)**
  - Update `docs/PLAN.md` (`greenlight fix`: 82/82 auto-fixable ktlint 1.8.0 standard rules; remaining 19 are report-only or no-ops).
  - Update `docs/CI-PARITY-PLAN.md` summary table (`B2` model export, `B1`/`B3`, and published `v0.1.1` release status).
  - Update `docs/KNOWN-GAPS.md` (remove resolved `WrongThread`/`WrongThreadInterprocedural` over-report entry from `#147` and resolved Java-guard entries for `DefaultUncaughtExceptionDelegation`, `CredentialManagerMisuse`, and `MissingClass`).

---

## Batch 2 — Fast, Selective, CI-Cacheable `greenlight model`

Removes the primary Detekt CI adoption blocker: making model generation fast, scoped to what CI actually runs, and 0 s on build-file cache hits.

- [x] **2.1 Variant & scope filtering on `greenlight model` (`src/model/classpath.init.gradle`, `src/model/gradle.rs`)**
  - Added `--build-type <name>` and `--variant <name>` (repeatable / comma-separated) so `classpath.init.gradle` only resolves matching `*CompileClasspath` / `*RuntimeClasspath` configurations (e.g. `debug`, `freeDebug`), skipping unused build types and flavors (`release`, `benchmark`, etc.) while keeping pure JVM configurations intact.
  - Added `--no-manifests` (and alias `--detekt-only`) to skip `*RuntimeClasspath` resolution, AAR `android-manifest` transforms, and `lint.jar` discovery when only Detekt type resolution is needed.
- [x] **2.2 CI cache ergonomics (`src/model/gradle.rs`, `src/model/key.rs`)**
  - Added `greenlight model --print-key [ROOT]` to print the 32-hex staleness key for CI cache keys (`actions/cache`) without invoking Gradle.
  - Added `greenlight model --if-stale [ROOT]` to exit `0` immediately without invoking Gradle when `.greenlight/model` already exists, matches `staleness_key(root)`, has no `failed` entries or JDK mismatch, and all referenced classpath files exist on disk.
- [x] **2.3 Faithful Gradle `detekt` task export (`src/model/classpath.init.gradle`, `src/model/mod.rs`, `src/engine.rs`)**
  - Emits `detekt-flag <project> <task> enabled <true|false>` plus `detekt-ignored-build-type`, `detekt-ignored-flavor`, and `detekt-ignored-variant`.
  - `Engine::new` skips disabled tasks (e.g. `:m:detekt` with `enabled = false` or disabled `detektBuildScripts`), prefers enabled variant tasks (`detektDebug`), and automatically translates `ignoredBuildTypes` / `ignoredFlavors` / `ignoredVariants` into detekt excludes (`src/<bt>/**`, `src/*<Bt>/**`).
- [x] **2.4 Third-party AAR `lint.jar` inventory (`src/model/classpath.init.gradle`, `src/model/mod.rs`, `src/model/gradle.rs`)**
  - Queries `artifactType = "android-lint"` in `classpath.init.gradle` to record external AAR `lint.jar`s (`lint-jar <coord> <path>` with portable paths).
  - Added `greenlight model --lint-jars [ROOT]` (using pure-Rust ZIP inspection of `META-INF/services/...IssueRegistry` and `META-INF/MANIFEST.MF` `Lint-Registry-v2` / `Lint-Registry`) and summary counts on `greenlight model`.
- [x] **2.5 Configuration-cache-compatible model extraction (`src/model/classpath.init.gradle`, `src/model/gradle.rs`)**
  - Rewrote `classpath.init.gradle` around `GreenlightModelTask extends DefaultTask` with configuration-time capture, lazy `Provider`s + static `Transformer`/`Spec` classes (zero Groovy closure/project capture), per-module `.tsv` files, and stable `.greenlight/init.gradle` + `.greenlight/model.out` paths.
  - Verified live on Gradle 8.8 `--configuration-cache` (cold store + 1 s warm reuse). `greenlight model` now honors the build's own configuration-cache setting by default and automatically retries once with `--no-configuration-cache` if a repo's own plugin fails CC (`--no-configuration-cache` flag also available).

---

## Batch 3 — 100% Built-In Detekt Parity, Custom Rule API & Shadow-Mode Ergonomics

Closes the remaining Detekt rule gap, makes porting custom Detekt/Lint rules straightforward, and streamlines shadow-mode PR verification and baseline maintenance.

- [x] **3.1 Port `UnsafeCast` (`src/rules/detekt/unsafe_cast.rs`, `src/rules/inventory.rs`)**
  - Implemented `UnsafeCast` on the typed second pass matching Kotlin FIR's `FirCastOperatorsChecker` / `shouldReportAsPerRules1` (with smart-cast flow types, `Nothing`/`Nothing?`, numeric-cast and both-nullable exclusions, JVM builtin interface guards, and `@Suppress("CAST_NEVER_SUCCEEDS")`), staying silent on `Unknown` or incomplete hierarchies.
  - Added unit tests and `tests/fixtures/types/UnsafeCast` verified with 0 extra / 0 missed.
- [x] **3.2 Expand the public custom-rule API (`src/api/mod.rs`, `src/api/detekt.rs`, `src/api/lint.rs`, `src/plugin.rs`)**
  - Extended `Resolver`, `RuleContext`, `JavaContext`, and plugin `QueryFn` opcodes with `type_of_expr`, `type_of_ref`, `receiver_type`, `class_properties`, `class_annotations`, `class_has_annotation`, and `is_in_composable`.
  - Extended `api::lint::Uast` with `File`, `Import`, `Property`, `ValueParameter`, and `ReferenceExpression` hooks, and added `visit_value_parameter` to `api::detekt::Rule`.
  - Added `visits_scripts()` (`wants_scripts()`) so custom `api::detekt::Rule` and `api::lint::Detector` can visit Kotlin scripts (`*.kts`, `build.gradle.kts`) without polluting global `.kt` resolution.
  - Added worked tests in `tests/ported_rules.rs` covering boolean parameter naming, transitive `@Serializable` property checks, expanded UAST/Compose/receiver queries, and Gradle script checks.
- [x] **3.3 Shadow-mode `greenlight parity` (`src/cli.rs`, `src/baseline.rs`)**
  - Added `--changed-since <ref>` / `--staged` / `--files-from` / path targeting, `--baseline <file>` (filtering baselined findings from both `greenlight` and external reports), and `--json` output on `greenlight parity`.
- [x] **3.4 Incremental baseline maintenance (`src/baseline.rs`, `src/cli.rs`)**
  - Added `greenlight baseline --prune [PATH...]` (drop only stale entries whose findings are gone, without adding new findings) and `greenlight baseline --update [PATH...]` (refresh entries only for targeted paths/changed files while preserving all other files' entries).

---

## Batch 4 — Merged-Manifest Lint Parity, Over-Report Audit & Release

Advances Android Lint parity for multi-module app builds and packages everything into a prebuilt release.

- [x] **4.1 Shared merged-manifest & app-scoped `checkDependencies` model (`src/project.rs`, `src/lintopts.rs`, `src/model/`, `src/rules/lint/`)**
  - Added shared `Project::transitive_deps`, `Project::substitute_placeholders`, `Project::merged_manifests`, and `Project::visit_merged_manifests` helpers and refactored `RtlDetector` (`src/rules/lint/rtl.rs`) to use them (including `${...}` placeholder substitution in `android:supportsRtl` and per-module `minSdk` evaluation).
  - Exported `compile_sdk`, per-variant `variant-sdk` (`productFlavors`/`buildTypes`), and `res-config` (`resourceConfigurations`) in `src/model/classpath.init.gradle` / `src/model/mod.rs` / `src/model/gradle.rs`, and wired `res_configs` into `MissingTranslation` (`src/rules/lint/translation.rs`).
  - Added `[lint] app-modules` / `--app-modules` (`"*"` = all app modules) in `src/config.rs`, `src/cli.rs`, and `src/lintopts.rs` so modules unreachable from any selected app module are not over-checked when matching `./gradlew :<app>:lint`.
- [x] **4.2 Audit remaining `docs/KNOWN-GAPS.md` over-report suspects**
  - Audited `ExifInterface`, `HardwareIds`, `ServiceCast`/`WifiManagerLeak`, and `InvalidAnalyticsName`: fixed `ServiceCast` over-reports on `is`/`!is` checks, local `typealias` casts, and `getApplication()` `WifiManagerLeak`; fixed `HardwareIds` over-reports on shadowed `Build`/`SERIAL`, catch-guarded direct reflection, and `is`/`!is`; fixed `InvalidAnalyticsName` over-reports on non-2-arg `logEvent`/`put*` and shadowed local `Bundle` variables; guarded shadowed `ExifInterface` declarations and updated `docs/KNOWN-GAPS.md`.
- [x] **4.3 Multi-composite `greenlight init` (`src/init.rs`, `src/init/typed.rs`)**
  - Followed sibling `includeBuild("../...")` convention builds from `settings.gradle(.kts)` so shared monorepo convention plugins are read automatically without hand-copied exclude lists.
  - Auto-emitted `[[detekt.sets]]` for active `detektBuildScripts` tasks (`detekt-kts.yml` over `**/*.gradle.kts`) and translated `ignoredBuildTypes` / `ignoredFlavors` / `ignoredVariants` into `[detekt] exclude` globs during `greenlight init`.
- [x] **4.4 Prep release `v0.1.2` (`Cargo.toml`, `Cargo.lock`)**
  - Bumped `Cargo.toml` and `Cargo.lock` to `0.1.2` (triggers full 7-target release-leg + clean-container CI checks on the PR); after the stacked PRs merge to `main`, run `git tag v0.1.2 && git push origin v0.1.2` per `docs/RELEASING.md` to publish prebuilt Linux (`x86_64` / `aarch64`, glibc + musl), macOS (`arm64` / `x86_64`), and Windows binaries with checksums and provenance.
