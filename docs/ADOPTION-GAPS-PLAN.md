# Adoption Gaps Plan: Multi-Composite CI Replacement

Actionable engineering plan closing the remaining gaps for replacing `ktlintCheck`, `Detekt` (with type resolution), and Android `Lint` in large, multi-composite Android/Kotlin monorepos.

---

## Batch 1 — Correctness, Parity Tooling & Doc Hygiene (Current)

Immediate fixes that unblock accurate shadow-mode verification and eliminate known false positives and stale documentation.

- [x] **1.1 Fix `dittomark parity` model loading & multi-report globs (`src/cli.rs`)**
  - Load `.dittomark/model` *before* `Engine::new(cfg)` in `cmd_parity` (matching `cmd_check`), so model-exported `android.lint {}`, `vectorDrawables`, custom `sourceSets`, and `detekt` configs/excludes take effect during parity runs.
  - Honor `--require-model` in `cmd_parity` (exit 2 when the model is missing/stale).
  - Make `--detekt-report`, `--lint-report`, and `--ktlint-report` repeatable and accept glob patterns (e.g. `**/build/reports/detekt/debug.xml`, `**/build/reports/ktlint/**/*.xml`), failing cleanly if a glob matches zero files so typos never look like "0 missed".
  - Add integration tests verifying model-backed parity, `--require-model`, repeatable flags, and globs.
- [x] **1.2 Fix `RtlEnabled` merged-manifest false positives in Gradle builds (`src/rules/lint/rtl.rs`)**
  - Match `RtlDetector` (`afterCheckRootProject` + `getMergedManifestRtlSetting`): in Gradle multi-module builds, evaluate `RtlEnabled` per main project (`mains(p, file)`), inspect merged manifests (main module, transitive `project_deps`, and `.dittomark/model` external AAR manifests), require an `<application>` element in the merged manifest, never report `RtlEnabled` on library manifests when covered by an app (or when an app exists in the build), and apply `android:supportsRtl="false"` per main project.
  - Keep command-line (non-Gradle) layout behavior byte-exact on all 21 `tests/fixtures/lint/rtl/` fixtures.
  - Add multi-module Gradle unit/integration tests covering app+library, AAR manifest, `supportsRtl="false"`, and library-without-`<application>` cases.
- [x] **1.3 Clean up stale docs (`docs/PLAN.md`, `docs/CI-PARITY-PLAN.md`, `docs/KNOWN-GAPS.md`)**
  - Update `docs/PLAN.md` (`dittomark fix`: 82/82 auto-fixable ktlint 1.8.0 standard rules; remaining 19 are report-only or no-ops).
  - Update `docs/CI-PARITY-PLAN.md` summary table (`B2` model export, `B1`/`B3`, and published `v0.1.1` release status).
  - Update `docs/KNOWN-GAPS.md` (remove resolved `WrongThread`/`WrongThreadInterprocedural` over-report entry from `#147` and resolved Java-guard entries for `DefaultUncaughtExceptionDelegation`, `CredentialManagerMisuse`, and `MissingClass`).

---

## Batch 2 — Fast, Selective, CI-Cacheable `dittomark model`

Removes the primary Detekt CI adoption blocker: making model generation fast, scoped to what CI actually runs, and 0 s on build-file cache hits.

- [ ] **2.1 Variant & scope filtering on `dittomark model` (`src/model/classpath.init.gradle`, `src/model/gradle.rs`)**
  - Add `--build-type <name>` / `--variant <name>` (repeatable) so `classpath.init.gradle` only resolves matching `*CompileClasspath` / `*RuntimeClasspath` configurations (e.g. `debug`), instead of every build type and product flavor (`release`, `benchmark`, etc.).
  - Add `--no-manifests` (or `--detekt-only`) to skip `*RuntimeClasspath` resolution and AAR `android-manifest` transforms when only Detekt type resolution is needed.
- [ ] **2.2 CI cache ergonomics (`src/model/gradle.rs`, `src/model/key.rs`, `action.yml`)**
  - Add `dittomark model --print-key [ROOT]` to output the exact 32-hex staleness key for CI cache keys (`actions/cache`).
  - Add `dittomark model --if-stale [ROOT]` to exit `0` immediately without invoking Gradle when `.dittomark/model` already exists and matches `staleness_key(root)` (with all referenced artifacts present).
  - Document the cached-model CI workflow pattern and optionally wire model caching into `action.yml`.
- [ ] **2.3 Faithful Gradle `detekt` task export (`src/model/classpath.init.gradle`, `src/model/mod.rs`, `src/engine.rs`)**
  - Emit `detekt-enabled <project> <task> <true|false>` and task `source` roots / `ignoredBuildTypes` so disabled tasks (e.g. `:m:detekt` with `enabled = false`) are skipped and active variant tasks (e.g. `detektDebug`) drive configuration and source-set inclusion automatically.
- [ ] **2.4 Third-party AAR `lint.jar` inventory (`src/model/classpath.init.gradle`, `src/model/mod.rs`, `src/cli.rs`)**
  - Query `artifactType = "android-lint"` (or inspect resolved AARs) in `classpath.init.gradle` to record which external dependencies ship a `lint.jar` (`lint-jar <coord> <path>`).
  - Surface this inventory (e.g. via `dittomark rules --model` or a `model` summary line) so adopters immediately know which library lint checks exist in each composite and which need `[import] lint`.
- [ ] **2.5 Configuration-cache-compatible model extraction (`src/model/classpath.init.gradle`, `src/model/gradle.rs`)**
  - Investigate replacing `--no-configuration-cache` / `doLast` project access with configuration-time provider capture (or a Gradle `BuildService` / `FlowAction`) so `dittomark model` can reuse Gradle's configuration cache on large monorepos.

---

## Batch 3 — 100% Built-In Detekt Parity, Custom Rule API & Shadow-Mode Ergonomics

Closes the remaining Detekt rule gap, makes porting custom Detekt/Lint rules straightforward, and streamlines shadow-mode PR verification and baseline maintenance.

- [ ] **3.1 Port `UnsafeCast` (`src/rules/detekt/unsafe_cast.rs`, `src/rules/inventory.rs`)**
  - Implement `UnsafeCast` on the typed second pass (reusing `flow_type`, `type_of_ref`, and subtype queries from `cast_to_nullable_type.rs`), staying silent on `Unknown`.
  - Verify 0 extra / 0 missed against `detekt 2.0.0-alpha.7` fixtures.
- [ ] **3.2 Expand the public custom-rule API (`src/api/mod.rs`, `src/api/detekt.rs`, `src/api/lint.rs`, `src/plugin.rs`)**
  - Extend `Resolver` with `type_of_expr(node)`, `type_of_ref(type_ref)`, `receiver_type(call)`, class property/member inspection by FQ name, and `is_in_composable(node)`.
  - Extend `api::lint::Uast` with `Property`, `ValueParameter`, `Import`, `File`, and `ReferenceExpression` hooks.
  - Ensure custom `api::detekt::Rule` and `api::lint::Detector` can visit Gradle Kotlin scripts (`build.gradle.kts`) when configured.
  - Add worked tests covering typed custom detekt + custom lint rules (e.g. boolean parameter naming, Compose parameter/call checks, transitive `@Serializable` property checks, Gradle script checks).
- [ ] **3.3 Shadow-mode `dittomark parity` (`src/cli.rs`, `src/oracle.rs`)**
  - Support `--changed-since <ref>` / `--staged` / `--files-from`, `--baseline <file>`, and `--json` output on `dittomark parity` so shadow-mode PR jobs can diff only newly introduced findings between `dittomark` and the original tool.
- [ ] **3.4 Incremental baseline maintenance (`src/baseline.rs`, `src/cli.rs`)**
  - Add `dittomark baseline --prune` (remove only entries whose findings no longer exist, without adding new findings) and `dittomark baseline --update [PATH...]` (refresh entries only for the targeted paths/modules) to reduce merge conflicts and master-drift friction.

---

## Batch 4 — Merged-Manifest Lint Parity, Over-Report Audit & Release

Advances Android Lint parity for multi-module app builds and packages everything into a prebuilt release.

- [ ] **4.1 Shared merged-manifest & app-scoped `checkDependencies` model (`src/project.rs`, `src/lintopts.rs`, `src/rules/lint/`)**
  - Consolidate merged-manifest resolution (app manifest + transitive `project_deps` + external `lib_manifests` + `manifestPlaceholders` substitution) into a shared helper used across manifest-dependent lint checks.
  - Export `resConfigs` and per-variant SDK levels in `dittomark model`.
  - Support app-scoped `checkDependencies` filtering so modules unreachable from any app module aren't over-checked when matching `./gradlew :<app>:lint`.
- [ ] **4.2 Audit remaining `docs/KNOWN-GAPS.md` over-report suspects**
  - Triage and fix any over-reports in `ExifInterface`, `hardware_id`, `service_cast`, `firebase_analytics`, and re-verify the remaining Wave 1–4 checks (`AppCompatMethod`, Gradle-only fixtures) against lint 9.6.
- [ ] **4.3 Multi-composite `dittomark init` (`src/init.rs`)**
  - Auto-emit `[[detekt.sets]]` for `detektBuildScripts` (`detekt-kts.yml`) and respect `ignoredBuildTypes` (`release`, `benchmark`) during `dittomark init`.
  - Make onboarding sibling composites in a monorepo one command per composite without hand-copied exclude lists.
- [ ] **4.4 Cut release `v0.1.2`**
  - Bump `Cargo.toml` version and publish prebuilt Linux (`x86_64` / `aarch64`, glibc + musl), macOS (`arm64` / `x86_64`), and Windows binaries with checksums and provenance.
