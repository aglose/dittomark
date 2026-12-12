# v0.3.1 / v0.4.0 Plan: the adopter's v0.3.0 evaluation

Status: **proposed** (2026-12-11). Written against `origin/main` at v0.3.0 (`e2fea4a7`). Branch the
work from `origin/main`.

Input: the adopter's evaluation and gaps documents for v0.3.0 (four-composite Android monorepo,
private; we cannot see it), CI runs of 2026-12-11. Every open item was checked against the v0.3.0
code.

Words used below: **measured** means it was run for this plan; **read** means it was taken from the
code or a jar; **inferred** means neither. Nothing here was run against the adopter's code.

Related plan: `docs/TWO-TIER-CI-PLAN.md` (the Android lint gap). It is Batch 4 here and is not
repeated.

---

## 1. Where the evaluation's gaps stand

The adopter's verdict on v0.3.0: ktlint check and format can be replaced; detekt "not yet"; lint
"no". With the model, 112 errors that no real baseline holds (arcas 6, studio 2, callisto 50,
home 54). 96 of them come from two causes.

| Gap in the evaluation | Size | Cause on v0.3.0 | Planned in |
|---|---|---|---|
| compose-rules newer than 0.6.2 run despite `compose-rules-version = "0.6.2"` | 74 false errors | Read: the version is consulted in one place only (`ModifierEra`). No rule is gated by the release that introduced it | Batch 1 (1.1) |
| `init` on home writes the convention plugin's lint options only in 11 `[[lint.modules]]` entries | 3,631 findings vs 1,041 | Read: one attributed module is enough to comment out the global `[lint]` options | Batch 1 (1.2) |
| Build scripts reported with the model | 22 false errors (home 16, callisto 3, arcas 3) | **Not determined.** Two real-detekt behaviours we have never measured are candidates | Batch 1 (1.3) |
| Lint and detekt residuals with the model | 16 (callisto 10, home 6) | Unknown; each needs the finding's code | Batch 1 (1.4) |
| Custom rules from source: 0 of 14 run | 2 refused for `config`, 2 typed, 10 off | Measured: `by config(default) { transform }` is an unproven row. Typed rules are out of scope by design. The 10 are off correctly (the adopter's services file) | Batch 2 |
| `init` does not write `rule-sources` | 1 hand edit | Read: only `detektPlugins(project(...))` is followed; a Maven coordinate is dropped | Batch 2 (2.3) |
| Model step 3-8 min, almost all Gradle configuration | 191-499 s per composite | Read: the hook is small (21.6 s of 490 s on home). The cost is a second Gradle configuration | Batch 3 |
| Lint coverage, custom lint detectors, library `lint.jar`s | about half of the lint baseline entries | By design | Batch 4 (`TWO-TIER-CI-PLAN.md`) |
| `fix` with every rule on | 21 of 15,053 files differ | Unknown; needs the per-rule table | Batch 5 |
| detekt baseline match 79% (home), 55% (callisto) | callisto: 577 of the unmatched are the custom rules | The rest is unexplained; the import report's buckets will say | Batch 5 |
| `UseKtx` silent without a classpath | 9 findings fewer | Intended (lint's `require-present`) | None |
| `--changed-since` saves no time | | Needs the per-file cache (XL) | Not planned |
| The adopter's Gradle-only checks, `.java` sources | | Not a tool gap; out of scope | Not planned |

Without the first and third rows the adopter's residual is 0 / 0 / 10 / 6.

---

## 2. Batch 1: false errors and regressions (v0.3.1)

These make a gate fail for no reason or make `init` output unusable. They go first.

### 1.1 Gate every compose rule by the release that introduced it

Read:

- `ComposeRulesVersion` (`src/config.rs:65-95`) is parsed, and filled from the TOML, then the
  model, then `LATEST` (0.6.10). Its only reader is `ModifierEra::of`
  (`src/rules/detekt/compose_common.rs:431`).
- All nine rules ported in v0.2.4 have `default_active: true` in their `META`. With a `Compose:`
  section in the YAML and `buildUponDefaultConfig: true`, a rule the YAML does not name takes that
  default (`Config::rule_state`, `src/config.rs:837`).
- `Config::rule_place` (`src/config.rs:829`) already returns "this release does not have the rule"
  for detekt's own rules (`DetektVersion::place`). It does not look at the compose-rules version.
- `docs/KNOWN-GAPS.md:308` records the gap ("a rule a release did not have still runs").

Work:

- [ ] **Table of releases.** A maintainer script under `tools/` reads the rule set provider and the
  bundled `config.yml` of each `io.nlopez.compose.rules:detekt` jar from 0.6.0 to 0.6.10 (by
  checksum) and writes, per rule: first release, and default `active` per release. All 43 rules,
  not only the nine. The table is generated and committed; it is not written by hand.
- [ ] **Use it in `rule_place`.** For the `Compose` set, a rule whose first release is later than
  the version in effect is off, and a YAML `active: true` does not turn it on. A rule's default
  `active` follows the release's own `config.yml`.
- [ ] **Tests.** A unit test beside `default_active_rules_follow_the_version`; fixtures made by the
  real 0.6.2 plugin for `MissingNonRestartableComposable`, `ModifierShouldBeForwardedToEveryBranch`
  and `UnnecessaryLaunchedEffect` (empty `expected.xml`).
- [ ] Docs: `KNOWN-GAPS.md:308`, the README's key description, and `TRYING-IT-OUT.md:33`, which
  still says 0.6.8.

Done when the three rules are silent at 0.6.2 and unchanged at 0.6.10, and no other compose
fixture moves. Expected for the adopter: 74 errors gone.

Open: what real detekt does with `active: true` for a rule the plugin jar does not have (ignore,
or fail config validation). Measure it with the 0.6.2 jar; greenlight stays silent either way.

### 1.2 `init`: lint options of a convention plugin that is applied indirectly

Read (`src/init.rs`):

- Per-module attribution (`by_convention`, line 922) looks only at each module's own build script
  (`applies()`, line 1066). A plugin applied by another plugin, or from a root `subprojects {}`
  block, is attributed to no module.
- The per-module list is dropped in favour of the global table only when every module has an
  identical entry (line 990). The root's entry is counted on one side of that comparison and not
  the other.
- `render` (line 2028): if any module has an entry with options, the global options are written
  as comments. At check time `[[lint.modules]]` adds to `[lint]`; with `[lint]` commented out, a
  module without an entry has nothing.
- The code is from v0.2.4. The existing `LinterPlugin` fixture (`tests/init.rs:819`) never
  registers the plugin id, so it does not reach this path.

Inferred for home: 11 `big-bang-v2/*` scripts name the linter plugin's id themselves; the other
~830 get it through another convention plugin. callisto has no module that names it directly.

Work:

- [ ] **Never lose the global options.** When attribution does not cover every module, write the
  convention options under `[lint]` as v0.2.3 did, and let `[[lint.modules]]` entries hold only
  what differs for a module.
- [ ] **Follow plugins that apply plugins** (`pluginManager.apply(X::class.java)`, `apply("id")`
  inside a convention plugin), using what `applies_class` and `applied_plugins` already read, and
  treat a root `allprojects {}` / `subprojects {}` application as every module.
- [ ] Fix the root entry's count at line 990.
- [ ] **Test**: registered `co.linter` and `co.common`; `CommonModulePlugin` applies
  `LinterPlugin`; two modules name `co.common`, one names `co.linter`. Expect the options under
  `[lint]` and no entry that only repeats them.

Done when that project gives the same check result as a hand-written `[lint]`. Expected for the
adopter: home `init` plus their overlay gives 1,041 again.

### 1.3 Build scripts with the model

The adopter sees formatting findings (`ArgumentListWrapping`, `TrailingCommaOnCallSite`,
`Indentation`, `BlockCommentInitialStarAlignment`) on scripts their `detektBuildScripts` task
passes: 12 on home's root script, 4 + 3 + 3 on module scripts. arcas's 3 were gone in v0.2.2 and
are back.

Read:

- The model's sets are built only when `greenlight.toml` has no `[[detekt.sets]]`
  (`src/engine.rs:421`). A build-script task with no recorded `buildUponDefaultConfig` gets
  `false` (line 671). The value is read from the realized task
  (`src/model/classpath.init.gradle:641`).
- The set logic did not change between v0.2.2 and v0.3.0, except to skip more. #161 changed how
  tasks are found (by the task container's schema, then `getByName`).
- **detekt's Gradle plugin 2.0.0-alpha.7 gives every `Detekt` task the extension's
  `buildUponDefaultConfig`, `config` and `allRules`** as conventions
  (`SharedTasksKt.setDetektTaskDefaults`, `tasks.withType(Detekt).configureEach`, read from the
  jar's bytecode). alpha.6's `SharedTasksKt` does not reference the extension's value. alpha.5,
  which the adopter runs, was not at hand. So whether a hand-registered `detektBuildScripts` task
  runs with `true` or `false` depends on the plugin release, and we have assumed `false`.
- **greenlight's ktlint-wrapper rules do not read `.editorconfig`**
  (`src/rules/detekt/ktlint_wrapper.rs` builds its properties from detekt options only). The
  adopter's `.editorconfig` has about 70 `ktlint_standard_*=disabled` lines. Whether real detekt's
  wrapper honours them is not established.
- No test runs the init script against a real Gradle build, and no test has a formatting rule on a
  `.gradle.kts` file under a model set.

The findings fit "the task really runs with defaults on, and real detekt is silent for another
reason" as well as "greenlight uses the wrong flag". The code does not settle it.

Work:

- [ ] **Oracle project first** (`tools/` plus a recorded result in this document): a small Gradle
  build with a convention plugin that sets the extension's `buildUponDefaultConfig` to `true` and
  registers `detektBuildScripts` on every project including the root; scripts with leading spaces
  and an unwrapped argument list; an `.editorconfig` that disables `indent`. Run real detekt
  2.0.0-alpha.5 and alpha.7 and record, for each: the task's effective flag, and what is reported
  with and without the `.editorconfig`. Then `greenlight model` and `check` on the same tree.
- [ ] Fix what differs. Likely one or both of: the flag (keep the recorded value; revisit the
  `false` fallback per release), and `.editorconfig` for the wrapper rules (which would also apply
  to `.kt` files, so it needs its own fixtures from the real wrapper).
- [ ] **Bisect arcas's regression** on the oracle project with the v0.2.2, v0.2.3, v0.2.4 and
  v0.3.0 binaries, comparing the model's `detekt-*` lines as well as the findings.
- [ ] Tests from the oracle's output: a root build-script task with main defaults on; a
  formatting rule on a script under a model set; a module whose main task has its own config and
  no build-script task (`sub_groups`, `src/engine.rs:719`, the one place a module's scripts take
  the main task's flag).

Done when greenlight and real detekt agree on the oracle project for both releases. Expected for
the adopter: 22 errors gone; to be confirmed by their rerun, since the cause is not proven.

### 1.4 The 16 residuals

`PrivateResource` 8 and `InlinedApi` 1 (callisto); `VisibleForTests`,
`UseOfNonLambdaOffsetOverload`, `UnsafeIntentLaunch`, `FrequentlyChangingValue`,
`BinaryOperationInTimber` (home, one each); `UnusedPrivateProperty` (one each).

- [ ] Reproduce each from a snippet (section 9). Candidate for `PrivateResource` (read,
  `KNOWN-GAPS.md:89`): a module that declares `<public>` resources is not modelled.
- [ ] One real-lint or real-detekt fixture per cause before any fix.

No count is promised here. Without the snippets this item cannot start.

### 1.5 A source rule that stops must not look like one that runs

Measured on a probe project with the v0.3.0 binary: a rule that reads a map-valued option
(`thresholds: {a.A: 3}`) is admitted, shows `runs`, then stops at its first use with a warning,
and none of its findings are reported. Ratchet rules are likely to read maps.

- [ ] Read YAML maps against the default's type (`convert()`, `src/rulesrc/detekt/rows.rs:100`),
  proven by a probe.
- [ ] Until a stop cannot happen: a stopped rule is reported by `rules --sources` and counted by
  `require-rule-sources`, and its baseline entries are held, not counted as gone. Check the second
  half first; it may already hold.

---

## 3. Batch 2: the adopter's 14 custom rules

Target: every rule either runs, or is named with its blocking construct and covered by the
hand-off. "Start with `BooleanParameterNaming`" (the adopter's words): it holds 571 of callisto's
baseline entries.

### 2.1 `config` forms (v0.3.1)

Measured on probe projects with the v0.3.0 binary:

| Form | Today |
|---|---|
| `Rule(config, ...)`, also through an abstract base class | runs |
| `by config(default)` (String, Int, Boolean, list) | runs |
| `config.valueOrDefault(key, default)` | runs |
| **`by config(default) { transform }`** | **refused: `config (not in the allow-list)`** |
| `config.subConfig(...)` | refused (row unproven, code exists) |
| `config.valueOrNull(...)`, `config.parent`, `parentPath` | refused (no row) |

The first refused form gives exactly the adopter's message, so it is the likely blocker in
`ViewModelRule.kt:18` (inferred; their source is unseen).

- [ ] Prove `config(default) { transform }` (`rows.rs:574`): a probe option in `ProbeOptions`
  (`tools/rulesrc/probe/detekt2`), with a transform to a set and to a map, run on alpha.5 and
  alpha.7; then mark the row verified.
- [ ] `Config.subConfig` (`rows.rs:570`), same route.
- [ ] `valueOrNull`, `parent`, `parentPath`: only if the adopter's blocker list names them.

Admission reports the first blocker only, so the two ViewModel rules may show a second one after
this. Section 9 asks for the full list.

### 2.2 The 10 rules behind the services file (v0.3.1)

greenlight is right to keep them off: real detekt 2.x does not load them either. That finding is
the most useful output of the adopter's run, and they will fix their services file.

- [ ] Before they do, they can already read each rule's first blocker: `rules --sources` prints it
  on "off" rows too (measured). Make that explicit: say in the "off" line that the rule would or
  would not run once its provider is loaded, with the full blocker (construct, file, line), which
  today only "not run" rows show.
- [ ] Triage their blocker list when it arrives. Row-sized blockers (a PSI member, a stdlib call)
  go into v0.3.1, each with its proof. Structural ones (`try`/`catch`, nested visitors, comment
  navigation) are sized separately.

Two of the ten are Gradle-script rules; `.kts` files and `[[detekt.sets]]` runs are in scope since
v0.3.0.

### 2.3 `init` finds a rule module added by coordinate (v0.3.1)

Read: `src/init/rule_sources.rs` follows `project(":x")` only. `init` already has the whole file
list.

- [ ] For `detektPlugins("group:name:version")`, look for a module in the repository that has a
  `META-INF/services/` file of either API generation's `RuleSetProvider` and whose directory name
  or `group` / artifact id matches the coordinate. One match: write `rule-sources`. Several or
  none: write it commented out, with the candidates.

### 2.4 Typed source rules (v0.4.0)

Read: `SourceRule` implements only the per-file hook (`src/rulesrc/run.rs:375`); the resolver is
not wired to source rules. Built-in `BooleanPropertyNaming`
(`src/rules/detekt/boolean_property_naming.rs`) already answers "is this declaration's type
`Boolean`" through `Sem::local_type`. Typed rules are 69 of the 155 refused rules in the corpus,
the largest kind.

- [x] **Corpus count** (2026-12-11, `docs/TYPED-SOURCE-RULES-COUNT.md`; two blind readers per
  rule, 14 disagreements adjudicated). All 69 really need types; 68 need library types (a
  model). Cumulative tiers: declared types only 3 rules; plus references (class fq names,
  supertypes, modifiers, annotations) 23 (7.1% of the corpus, 14 with no other blocker); plus
  call resolution 47; plus expression types 62; 7 beyond any resolver. Recommended first scope:
  declared types plus references. Both API generations need shims (32 rules 1.x, 37 2.x).
- [ ] **Design, then one gate.** A typed hook for source rules in the second pass; a small table
  mapping Analysis API calls (`analyze { }`, a declaration's `returnType`, `isBooleanType`,
  `expressionType`) to resolver answers. An unknown answer makes the rule say nothing for that
  node, as built-in typed rules do. Gate: probe rules run by real detekt **with a classpath**,
  zero extra findings on Element X.
- [ ] First release scope: declared types plus references (23 corpus rules). It covers what
  `BooleanParameterNaming` and `BooleanConstantNaming` most likely need (inferred), except that
  a `const val X = true` without a written type needs the literal's type.
- [ ] Without a model these rules are held like any typed rule.

This is the largest item in the plan and the one with the most design risk. It gets the session
model; the probe plumbing and fixtures around it do not.

### 2.5 Until then

The hand-off stays: `rules --sources --not-running --format detekt-yml`, a Gradle detekt run for
exactly those rules, `[import]`. No work, but the adopter's two-job setup depends on WP1 of
`TWO-TIER-CI-PLAN.md` (imported baseline entries survive the fast job).

---

## 4. Batch 3: the model step

Read: `greenlight model` starts its own Gradle run (`src/model/gradle.rs:259`). The hook works at
configuration time and is small; classpath resolution runs in the `greenlightModel` tasks. The
init script is written for the configuration cache, which is not turned off. `--only-stale` still
configures every project. The Action caches the library index, not the model.

The adopter's 3-8 min is a second Gradle configuration of a build they already configure in the
Detekt, Lint and APK jobs.

- [ ] **Attach to a Gradle run that exists** (v0.4.0, M). `greenlight model --print-init-script`
  writes the script; the user adds `-I <script> greenlightModel -Dgreenlight.outDir=...` to a job
  they already run; `greenlight model --ingest <dir>` does the read, merge, key and write that
  `generate()` does today after Gradle exits. Cost in that job: the hook plus resolution, not a
  configuration. This is also the natural shape for the deep job of `TWO-TIER-CI-PLAN.md`.
- [ ] **Cache the model in CI** (v0.3.1, S). The Action (or a documented recipe) restores
  `.greenlight/model` keyed by `model --print-key`, runs `model --if-stale`, and with
  `restore-keys` falls back to `model --only-stale`. Measure the hit rate against the adopter's
  "1 in 6 commits" figure, which predates the semantic key.
- [ ] **Configuration cache, measured** (v0.3.1, S). No document shows a warm hit of
  `greenlight model`. Measure on Element X: hit rate across commits, whether the model is
  identical on a hit, and that the timing line is right on a hit. Record it in
  `TRYING-IT-OUT.md`.
- [ ] Ask for the adopter's full timing line (section 9). If their build has the configuration
  cache on, "configured in 490.7 s" includes classpath resolution (`KNOWN-GAPS.md:236`), and
  `--no-tests` and narrower runtime classpaths matter more than this section assumes.

Not planned here: isolated projects (depends on the adopter's build and AGP), runtime classpaths
only where needed (changes library modules' findings).

---

## 5. Batch 4: Android lint

`docs/TWO-TIER-CI-PLAN.md`, unchanged. WP1 (imported entries survive the fast job) is a data-loss
fix and ships in v0.3.1. WP2 to WP5 follow in v0.4.0.

---

## 6. Batch 5: small

- [ ] `fix`: classify the 21 differing files once the adopter sends the per-rule table. Seven
  findings separate the two tools' outputs (8,217 vs 8,210).
- [ ] Baseline match: read the import report's buckets for home and callisto (section 9) before
  deciding there is work. callisto's ceiling without the custom rules is 72%.
- [ ] `KNOWN-GAPS.md` and `PLAN.md` updated with each batch.

---

## 7. Order and releases

**v0.3.1**, in this order:

1. 1.1 compose gating and 1.2 `init` (cause read, fix known; independent of each other).
2. 1.3 oracle project, then its fix.
3. 2.1 `config` rows, 2.2 "off" rows, 2.3 `init` coordinate, 1.5 stopped rules.
4. Model cache recipe and the configuration-cache measurement; two-tier WP1.
5. 1.4 and Batch 5 as the adopter's inputs arrive.

**v0.4.0**: typed source rules (2.4), model attach and ingest, two-tier WP2 to WP5.

Gate for v0.3.1: `tools/ci/test.sh` green; the oracle project agrees with real detekt; the
adopter's rerun with the model shows 0 / 0 / 10 / 6 or fewer errors that no real baseline holds.

Models: reading, fixture and probe plumbing, test runs and doc edits on a cheaper model at low or
medium effort. The session model for the 1.3 diagnosis, the 2.4 design and the final review.

## 8. Decisions needed

1. **`.editorconfig` for the wrapper rules.** If the oracle shows real detekt honours it, do we
   follow it in v0.3.1 (it touches `.kt` files and every wrapper fixture's assumptions) or hold it
   for v0.4.0 and only fix the flag?
2. **Typed source rules in v0.4.0**, or keep the hand-off as the permanent answer for typed rules?
   The corpus count in 2.4 should come before this decision.
3. **1.2 scope**: the safe fix only (global options always written) in v0.3.1, with transitive
   attribution later, or both now?
4. **Model attach**: is a flag pair (`--print-init-script`, `--ingest`) the right surface, or a
   Gradle plugin id the adopter applies?

## 9. Asks for the adopter

- **Build scripts:** from `.greenlight/model`, the `detekt-*` lines of the home root project and
  of one arcas module with an `Indentation` finding; whether their `greenlight.toml` files have a
  `[[detekt.sets]]`; the `check --stats` set lines. And one fact: does a script with leading
  spaces pass `detektBuildScripts` if `.editorconfig` is moved away?
- **Custom rules:** `greenlight rules --sources --json` (blockers only, no source); the shape of
  the ratchet YAML (scalar, list or map); whether CI detekt runs with a classpath.
- **Residuals:** for each of the 16, the reported line and enough of the declaration to reproduce;
  for `PrivateResource`, where the resource is defined and whether that module has a `public.xml`.
- **Model:** the full timing line of `greenlight model` on home, and whether the build has the
  configuration cache on.
- **`fix`:** the per-rule table for the 21 files. **Baselines:** the `baseline --import` report
  for home and callisto.
- Their side, not ours: add `CustomRuleSetProvider` to the 2.x services file, after the seeded
  `detektDebug` run they describe.
