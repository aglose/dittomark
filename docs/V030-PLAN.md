# v0.2.4 / v0.3.0 Plan: Adoption Gaps After v0.2.3 and Running Custom detekt Rules From Source

Status: **Batches 1-4 and Batch 5's inventory part (WP01-04, WP12) shipped in v0.2.4; source-rule
execution (WP05-11, 13, 14) and the speed and model items of Batch 2 that followed shipped in
v0.3.0.** Written 2026-12-10 against `main` at v0.2.3 (`3255ed6b`).

## Outcome in v0.3.0

Measured on the release branch unless noted; sections 2-5 and 6.3 below are the plan as written, not
what shipped. **measured** / **read** / **inferred** are as defined below.

- **Source rules run (Batch 5, WP05-11, 13, 14).** `[detekt] rule-sources` now runs the project's
  detekt rules from their Kotlin source, in-process, with no build and no JVM: a rule is admitted
  whole over its call graph when every PSI, stdlib and detekt row it reaches is proven, and it
  reports detekt's file, line, column, message, severity and baseline signature. Both API
  generations (2.x on alpha.5 and alpha.7, 1.x on 1.23.8) run, and so do `.kts` files and
  `[[detekt.sets]]` runs, which section 6.3 had left out. Of the 325 rules of the 46-repository
  corpus, **170 are admitted (52.3%)**, 155 refused (`tools/rulesrc/CORPUS-PARTITION.md`: type
  resolution 69, members not proven or not known 53, comment navigation 8, the rest 25). The first partition
  of the release, before the later PSI and stdlib rows, admitted 93.
- **Proof.** Every end-to-end case in `tests/rulesrc.rs` and every probe matches real detekt's
  report and baseline exactly. The differential gate ran real detekt (compiled rule modules, real
  compiler and baseline writer) and greenlight over the same files: **0 extra findings, 0 severity
  differences, 0 unexplained baseline entries**, over 124788 real findings of 28 admitted 2.x rules
  in 8 modules (greenlight reports 114959, `tools/rulesrc/DIFFERENTIAL.md`), and over 16 1.x modules
  with 64 admitted rules and about 39,000 files (`tools/rulesrc/DIFFERENTIAL-1X.md`). Every miss is a
  file greenlight does not run source rules on or a rule it stops, by design.
- **UX (WP12, v0.2.4 part, now with execution).** `greenlight rules --sources` (status of each
  rule: runs, off, or not run with the construct and place), `--not-running`, `--format
  detekt-yml` (the detekt run for the rest, with the `[import]` lines), one warning per active rule
  that does not run, `require-rule-sources`, `rule-sources-off`.
- **Speed (untyped).** `check --no-types` on Element X: **1.13 s to 0.59 s (-48%)** (figures supplied with the
  release task, not re-run for this document; same findings). Typed check: about -9%. Causes (read from the diffs): six
  hot-path fixes (`PrivateResource` lookups by `&str`, `manifest_info` memoised per file,
  `NullCheckOnMutableProperty`'s scan, `callees_of`, the import table read once per file,
  `AnnotatedNames::may_have`) and the tool-level include/exclude globs, which a build with a glob per
  module (about 800 on Element X) had copied into every rule's state: they are kept once per tool,
  indexed by directory, with a per-file scope memo in the project checks. Findings are byte-identical
  on Element X, typed and `--no-types`.
- **Library and API caches.** Keyed on the version, the commit, a hash of the sources
  (`build.rs`) and a store-format constant, not on the executable's modification time: a reinstalled
  binary of the same code keeps its warm cache (figures supplied with the release task: Element X **2.9 s warm, 9.2 s cold**).
- **Model.** `greenlight model --only-stale` resolves again only the modules a model is out of date
  for and merges them into the model on disk (on a scratch three-module build the merged model is
  byte-identical to a full run's); `[model] stale = "hold" | "drop" | "fail"` and
  `--stale-model hold|drop|fail` (`[types] stale-model`, `partial` and `ignore` still read).
- **Source-rule speed.** A PSI member is computed once per element and file, and `startsWith` /
  `endsWith` of valid UTF-8 strings compare bytes: rules that check a file's imports on every call
  (structured-coroutines, 38 rules) went from over 6 minutes to 78 s on a 1,273-file tree, same
  findings. Source rules are interpreted, so a rule doing that much work per node is still several
  times slower than the JVM's compiled code.
- **`check --stats`:** the setup breakdown, the conclusion, the project checks, the set stats kept,
  and the 15 slowest rules.

Not done:

- The differential gate was re-run on the final table (170 rules) but stopped before it finished:
  2.x over 11 modules (184,263 real findings, 0 extra) and 1.x over 23 modules (288,747 real
  findings). The 1.x run found 184 extra findings: 182 from one bug, a trailing lambda after a named
  argument bound to the first parameter (`joinToString(separator = "") { ... }` printed `", "`
  between words), fixed and proven by the `named_args` conformance program, after which that module
  has 0 extra; 2 were the comparison script turning `&#x85;` into `…` (HTML unescape), not
  greenlight. The modules it did not reach are covered by the end-to-end cases, the probes and the
  conformance programs only.
- The 155 refused rules: type resolution (typed source rules over the resolver, 69), members
  not yet proven or not known (53), comment, whitespace and KDoc navigation, PSI mutation and autocorrect,
  `try`/`catch` and the rest of section 6.8. No published rule jar is run (`-sources.jar` input).
- Admission does not type receivers (`docs/KNOWN-GAPS.md`); helpers in a module not listed in
  `rule-sources` are refused.
- Library cache keyed per archive, runtime classpaths only where needed, lazy second artifact view,
  isolated projects, and a per-file cache of stubs and pass-one facts so `--changed-since` skips the
  read (all as in the v0.2.4 outcome).

## Outcome in v0.2.4

Measured on the release branch unless noted. What was not done stays open below and is listed in
`docs/KNOWN-GAPS.md`.

- **Typed lint (1.1, 1.2):** `agp1` now reports exactly real lint's 8 findings (was 11, 6 extra);
  its app baseline holds 7 of 7. Element X's 10 `java.time` `NewApi` findings are gone (desugar
  record). HomeSafe holds 68 of 170 baseline entries (was 8; target was 170): 96 of the rest are
  `UnsafeOptInUsageError` in KMP modules the model does not resolve.
- **detekt baselines (1.3):** under alpha.5, Element X's unmatched entries go from 36,395 to 0; the
  alpha.5 fixtures' from 140 to 51 (none in the switched rules). alpha.6 is not verified.
- **Import report (1.4):** done.
- **Model (Batch 2):** done: stale-model policy (`--stale-model partial|ignore|fail`, default
  `partial`; a model from v0.2.3 reads as stale once), semantic key, `--no-tests`, timings, warm
  typed check 3.1-3.5 s to 1.8 s on Element X, module-keyed excludes, `--changed-since` pathspec,
  `--no-untracked`. Not done: runtime classpaths only where needed (would drop library modules'
  lint-jar and manifest records), lazy second artifact view, isolated projects, per-archive library
  cache. `model --only-stale` and the `[model] stale = "hold" | "drop" | "fail"` spelling
  (`partial` / `ignore` still read) followed in v0.3.0.
- **`fix` (Batch 3):** files differing from `ktlint -F`: Element X 6 to 1, rule repositories 9 to 1,
  HomeSafe 46 to 25. The rest is the wrapping-rule interplay.
- **Batch 4:** done, including the 9 missing compose-rules (each with real-plugin fixtures) and
  `compose-rules-version`.
- **Batch 5:** WP01-04 and WP12's inventory part done; the inventory finds 325 rules in the 309-rule
  corpus (the survey missed one repository's second copy). No source rule runs yet.

Input: an adopter's evaluation of v0.2.0 to v0.2.3 on a four-composite Android monorepo (private; we
cannot see it). Every gap in that evaluation was checked against the v0.2.3 code. Where a gap could
be reproduced, it was reproduced on public code: Element X, HomeSafe, hand-made Gradle projects run
through real AGP lint 9.3.2, the lint 9.4.0 CLI, detekt 1.23.8 / 2.0.0-alpha.5 / alpha.7 and
ktlint 1.8.0.

Words used below: **measured** means it was run for this plan; **read** means it was taken from the
code; **inferred** means neither.

---

## 1. Where the evaluation's gaps stand

| Gap in the evaluation | Status on v0.2.3 | Planned in |
|---|---|---|
| Custom detekt rules do not run (14 rules, 3 rule sets) | Open. No way to run them short of a hand rewrite or a JVM run | Batch 5 |
| `greenlight model` takes 3.5-7 min | PR #161 removes the task-realization cost (measured: the hook drops from 8-15 s to 2-4 s on Element X, model output identical). More remains | Batch 2 |
| Model key changes on about 1 in 6 commits | Open. Worse than reported: a stale model is **dropped whole**, so typed rules go quiet with a warning and a failing gate can pass (measured) | Batch 2 |
| Typed lint over-reports: `NewApi`, `InlinedApi`, `PrivateResource`, `NonObservableLocale`, `UseKtx`, `UnsafeOptInUsageError` | Open. **All reproduced locally** against real lint; ten distinct causes | Batch 1 |
| `ModifierReused` differences | Open. greenlight implements compose-rules 0.6.8; the adopter runs 0.6.2 (measured: 3 findings vs 9 on one fixture) | Batch 1 |
| detekt baseline entries match only 54-86% | Open. Largest measured cause: ktlint-wrapper signatures match alpha.7 only; under alpha.5, 36,395 of 61,268 wrapper entries match nothing on Element X | Batch 1 |
| Lint baseline entries barely match | Open. An app baseline made with `checkDependencies` names dependency-module files relative to that module; greenlight matches none of them (HomeSafe: 162 of 170 entries) | Batch 1 |
| Root `build.gradle.kts` checked under the main config | Fixed only when `greenlight.toml` has no `[[detekt.sets]]`; still reported with one (measured) | Batch 1 |
| `fix` vs `ktlint -F`, all rules on | Near parity. Element X: 6 of 4,769 files differ, 52 findings left vs 48. The v0.2.2 headline rules leave nothing. Two unseen corpora: 9 of 761 and 46 of 1,289 files differ | Batch 3 |
| `--changed-since` saves no time | Open. Any typed rule or lint project check forces a full read (`Engine::files_independent`): untargeted files already skip pass-one rules (`quiet`), but their stubs and trees feed cross-file resolution and the project checks, so skipping the read is exact only with a per-file cache of stubs and pass-one facts; there is no such cache | Batch 2 (small part), follow-up (cache) |
| Warm typed check 10-21 s | Open. Only library answers are cached; everything else is recomputed | Batch 2 |
| `init` misses convention-plugin `lint.disable`; `RtlCompat` without `min-sdk` | Fixed on v0.2.3 (read, and measured on a synthetic composite). Per-module scoping without a model is still missing | Batch 4 |
| GitHub Action 55 s cold | Open, small | Batch 4 |
| Library `lint.jar`s and custom lint detectors | Library checks are mostly ported, but nothing says which. Project `lintChecks` jars are not inventoried | Batch 4 |
| Lint coverage (50 unported checks) | Low value: HomeSafe's real baseline (170 entries, 22 ids) contains no unported id | Not planned |
| Lint findings in `.java` files | Out of scope by project rule | Reporting only, Batch 4 |
| The adopter's own Gradle checks (`validateFormatAndLint`) | Not a tool gap | Not planned |

---

## 2. Batch 1: over-reports and baseline carry-over (v0.2.4)

These are the items that make a real gate fail for no reason, or make an existing baseline not
carry over. Every item has a local reproduction and a real-tool oracle.

### 1.1 Typed lint over-reports

Reproduction for all of them: scratch project `agp1` (app with `checkDependencies`, library modules,
real AGP 9.3.2 lint). Real lint with its own baseline is green; greenlight v0.2.3 with a fresh model
reports 11 new findings, 6 of them over-reports.

- [ ] **`NewApi` / `InlinedApi` judged per library module instead of per linting app**
  (`src/rules/lint/api.rs`, `src/lintopts.rs`). Real lint with `checkDependencies` uses the app's
  `minSdk` and desugaring for a dependency's files. In `finish()`, evaluate each fact against the
  covering app; report if any covering app would. Likely the cause of most of the adopter's 16.
- [ ] **Desugaring set by a convention plugin is invisible** (`src/model/classpath.init.gradle`,
  `src/model/mod.rs`, `api.rs`). Emit a per-module `desugar` record and the `coreLibraryDesugaring`
  coordinates; prefer it over the script-text scan. Measured: Element X's 10 `NewApi` findings on
  `java.time.*` are all this.
- [ ] **`ApiDetector` exemptions not ported** (`api.rs`): D8 backported methods
  (`Long.hashCode`, `Math.floorMod`, ...), benign constant uses, and version-check exits through
  `when` or an exiting `else` branch. Five over-reports on one fixture against lint CLI 9.4.0.
- [ ] **`PrivateResource`** (`private_resource.rs`): drop a Kotlin reference when the resource is
  defined by any module in the covering app's dependency closure. Add the first real-oracle fixture
  for this check (it has none today).
- [ ] **`UseKtx`**: report only when the KTX extension class resolves on the module's classpath
  (lint's `require-present`, default true); report nothing with no classpath.
- [ ] **Library-shipped checks run regardless of the library version**: `NonObservableLocale` does
  not exist in Compose UI lint.jars before 1.11. Keep the module on each `lint-jar` model record and
  report a library-shipped issue only where a lint.jar on that module's classpath contains its id.
- [ ] **`UnsafeOptInUsageError`** ignores `lint.xml`'s `opt-in` option. No rule reads lint issue
  options today; wire the existing `Resolver::option`.
- [ ] **compose-rules version** (`compose_common.rs`): add `[detekt] compose-rules-version` (set by
  `init` and the model) and gate the post-0.6.2 behaviours of `ModifierReused` and
  `ModifierNotUsedAtRoot`. Which release between 0.6.3 and 0.6.7 introduced each change is not yet
  established.

### 1.2 Lint baseline matching

- [ ] **Port lint's `sameMessage`** as one function used by `src/baseline_import.rs` and
  `src/lintopts.rs`. Today a true `NewApi` finding fails to match an entry that differs only in
  "current min is N" (measured: 0 of 3). Also print `max(minSdk, guard)` so the message equals
  lint's.
- [ ] **Match `dependencies="true"` baselines against dependency modules** (both files): add a
  path tier after the exact match that tries modules the baseline's module depends on.
  Acceptance: `agp1` 7 of 7, HomeSafe 162 more entries held.

### 1.3 detekt baseline matching

- [ ] **ktlint-wrapper signatures for alpha.5 / alpha.6** (`src/signature.rs`, wrapper rules):
  those releases name the node the ktlint rule was visiting. Add it as a legacy signature tried by
  `baseline --import`. Measured ceiling: alpha.7 matches 52,145 of 52,146 on the same code.
- [ ] **Root build script with `[[detekt.sets]]`** (`src/engine.rs`): when a set targets Gradle
  scripts, the main run skips scripts no set took.
- [ ] **alpha.5 behaviour switches** for `CognitiveComplexMethod`, `OutdatedDocumentation`,
  `EndOfSentenceFormat`, `RedundantVisibilityModifier`, `TrimMultilineRawString`,
  `MultilineRawStringIndentation` (140 unmatched of 77,459 on the fixtures under real alpha.5).
- [ ] **Small**: signature of a brace-less `if` drops its trailing comment (the only mismatch in
  28,506 Element X entries); `ImplicitUnitReturnType` ignores its default
  `ignoreAnnotated: ['Test']`.

### 1.4 Import report that explains itself

- [ ] Split the two catch-all buckets of `baseline --import` (`src/baseline_import.rs`): for
  unmatched entries, *file gone / file out of scope / code changed / greenlight misses it /
  different signature*; for kept entries, *needs types / off in this config / not ported /
  Java source / already held by the module's own lint baseline*. Without this the match rate cannot
  be acted on by an adopter or by us.

---

## 3. Batch 2: the model and the typed check (v0.2.4)

- [ ] **Merge PR #161.**
- [ ] **A stale model must not silently disable typed rules** (`src/model/mod.rs:1149`,
  `src/cli.rs`). Measured on Element X: changing `-Xmx` in `gradle.properties` drops findings from
  371 to 341 and errors from 17 to 0. Steps: per-file hashes in the model; classify staleness as
  module-local or global; for module-local, keep the model and hold typed judgement only for the
  changed modules; add `greenlight model --only-stale`; add an explicit policy key so the default
  cannot pass a gate quietly.
- [ ] **Semantic staleness key** (`src/model/key.rs`). The key is raw text of every build-like
  file. Measured: a comment in the version catalog, a JVM-args change, an unreferenced
  `*.gradle.kts`, or a comment in a build-logic source each change it. Hash token streams, sorted
  catalog entries, `gradle.properties` minus a deny-list of keys that cannot affect resolution, and
  only build files of included projects.
- [ ] **Resolve less** (`classpath.init.gradle`): add `--no-tests`; resolve runtime classpaths only
  for app, feature and test modules; resolve the second artifact view only when the first is empty.
  Runtime classpaths are about 60% of resolution work (measured on Element X).
- [ ] **Stop forcing isolated projects off** (`src/model/gradle.rs`): wire each project's task from
  its own configuration so builds that support parallel configuration get it; retry once with the
  flags on failure.
- [ ] **Timing output**: `model` prints configure / hook / resolve; `check --stats` prints pass one,
  second pass, project checks, each detekt set, and top rules. The adopter's unexplained 2-4 s
  "setup" needs this before it can be diagnosed (not reproducible on Element X: 45-150 ms).
- [ ] **Warm typed check**: memoize resolved annotations per declaration; fix the two rules that
  dominate (`NullCheckOnMutableProperty`, `UnrememberedState`); reuse `Sem` allocations.
- [ ] **Per-module detekt excludes are matched linearly** (`src/engine.rs:520-634`): key them by
  module.
- [x] **Library cache key**: version, commit, a hash of the sources (`build.rs`) and a store-format
  constant, not the executable's mtime. Still open: keyed per archive.
- [x] **`--changed-since`**: pass the root as the git pathspec; `--no-untracked` in CI.

Follow-up, not in this milestone (XL): a per-file cache of stubs and pass-one facts so targeted runs
skip unchanged files.

---

## 4. Batch 3: `fix` residuals (v0.2.4)

Measured against ktlint 1.8.0 on three corpora; 61 differing files in total, all classified. Each
item has a minimal reproducer under `/tmp/greenlight-triage/ktlint-fix/`.

- [ ] `binary-expression-wrapping` needs two applications (18 of HomeSafe's 46 files).
- [ ] `wrapping` breaks a lambda's braces in separate applications (9 files; combined with the
  above, 46 → 19).
- [ ] `class-signature`: super type call not moved first (4 files).
- [ ] `no-consecutive-blank-lines` at end of file (4 files).
- [ ] `try-catch-finally-spacing`: empty `{}` block not expanded.
- [ ] `max_line_length` still applied when the rule is off through `ktlint_standard = disabled`
  (check and fix).
- [ ] Enum `;` after a commented last entry; blank line placement for annotated local declarations.
- [ ] KDoc that ktlint cannot parse: ktlint reports "Not a valid Kotlin file" and leaves the file.
- [ ] `parse-check` parses `.kts` as `.kt`.
- [ ] Remaining `argument-list-wrapping` / `chain-method-continuation` interplay (19 files, L).
- [ ] Document the three cases where `ktlint -F` produces code that does not parse and greenlight
  deliberately does not copy it.

---

## 5. Batch 4: reporting, init and the Action (v0.2.4)

- [ ] **`model --lint-jars` says what is covered**: read issue ids from each jar's class constants
  and print ported / needs types / not ported per jar. Also inventory project `lintChecks` jars and
  warn once that their ids do not run.
- [ ] **`[[lint.modules]]`** in `greenlight.toml` for per-module `min-sdk`, `disable` and friends
  without a model; `init` fills it from convention plugins instead of flattening to one global value.
- [ ] **Action**: drop the binary cache, download directly with checksum, run the library cache only
  when a model exists.
- [ ] Say once per run when minSdk-dependent checks are silent for N modules.
- [ ] Port `UnnecessaryLaunchedEffect` (89 entries on Element X) and the 8 other missing
  compose-rules.

---

## 6. Batch 5: run a project's detekt rules from their Kotlin source (v0.3.0)

### 6.1 Decision

greenlight reads the project's detekt rule module as Kotlin source and runs each admitted rule
in-process, with a small evaluator over a view of its own tree that is byte-exact with Kotlin PSI.
A rule is admitted whole or refused whole against an explicit allow-list. A refused rule is named
with file, line and the construct, never runs partially, and stays in the JVM run through the
existing `[import]` path.

Three designs were argued independently and judged against a corpus of **309 real custom rules
from 46 public repositories** (sources under `~/scratch/detekt-custom-corpus`, tables in its
`SURVEY.md`). On a 12-rule walk-through spread over the rule shapes:

| Design | Runs exactly, first release | Why not |
|---|---|---|
| Convert once to a YAML pack | 3 of 12 | Rules are programs: 40% walk ancestors or descendants, 82% use helpers, 56% use helpers in other files. A pack cannot express per-file state or loops over options without becoming a language, and it leaves two sources of truth |
| Generate a Rust plugin | 2 of 12 | Needs a Rust toolchain and a per-platform library in the adopter's repo, and static type inference over Kotlin |
| **Interpret from source (chosen, reduced)** | 7 of 12, 1 conditional, 4 refused | See risks below |

What the corpus says about limits: 21% of rules need type resolution and are refused in the first
release. The PSI surface has a long tail (193 distinct members), so coverage will grow by release.
No coverage figure is published until the real loader has partitioned the corpus (gate G2).

### 6.2 What the adopter sees

```toml
[detekt]
rule-sources = ["shared/detekt-rules"]   # Gradle module dir or source root
require-rule-sources = false             # true: exit 2 if an active source rule does not run
rule-sources-off = []                    # rule ids to keep out of greenlight
```

- `greenlight init` finds `detektPlugins(project(...))`, also in convention plugins, and writes
  `rule-sources`.
- `greenlight rules --sources` lists each rule: set, id, API generation, runs / refused / off, and
  the first blocking construct.
- `greenlight rules --sources --not-running --format detekt-yml` writes the detekt config and
  `[import]` snippet for exactly the rules that do not run.
- Configuration is detekt's own (`active`, `excludes`, `severity`, options). `@Suppress`, the
  baseline and `parity --custom` work unchanged. A rule is off unless the detekt config turns it on.
- Editing a rule takes effect on the next run, with no build.

### 6.3 First-release scope

In: `.kt` files; untyped rules; detekt 2.x guaranteed (verified on alpha.5 and alpha.7); detekt 1.x
in the same milestone behind its own oracle gate; exact line, column, message and baseline
signature.

Out, each a miss and never an extra finding: `.kts` files and `[[detekt.sets]]` runs; type-resolved
rules; whitespace, comment and KDoc navigation; autocorrect; published rule jars without sources.

The allow-list (language subset, stdlib, PSI members, detekt API) is generated from the same tables
the loader uses and printed by `greenlight rules --source-subset`.

### 6.4 How exactness is proven

1. **PSI view against real PSI.** A dump tool runs the real compiler from each pinned detekt jar and
   prints, per element, its class, parent, children, text range and every tabled member's value.
   `greenlight dump --psi-members` must print the same on `tests/parser`, HomeSafe and Element X.
   A member row that fails is removed, not patched.
2. **detekt semantics through probe rules** run by real detekt: visit order, pruning when `super`
   is not called, `Entity` locations and signatures, one instance per file, activation, options.
3. **Rule sets against real detekt with the compiled original**: `expected.xml` and a baseline for
   vendored Apache-2.0 / MIT rule modules; zero extra required.
4. **Evaluator conformance**: outputs written once by the real Kotlin runtime.
5. **Refusal soundness**: the admitted/refused split of every vendored module is a committed golden.
6. **Real-code gate before release**: every admitted rule over Element X and HomeSafe, zero extra.

CI stays `cargo test` with no JVM; oracles are produced offline and committed.

### 6.5 Gates

- **G1**: tier-1 PSI members byte-identical to real PSI. If not reachable, stop and ship only the
  inventory part.
- **G2**: the loader's partition of the 309-rule corpus is recorded.
- **G3**: zero extra findings on every fixture and both real projects.
- **G4**: measured cost on Element X before any fast path is built.

### 6.6 Work packages

New module `src/rulesrc/`; tooling under `tools/rulesrc/`. WP01 places every edit to shared files
(`lib.rs`, `config.rs`, `cli.rs`, `engine.rs`, `init.rs`) as a stub so later packages do not collide.

| WP | What | Depends on |
|---|---|---|
| 01 | Module skeleton, frozen interfaces (rule spec, IR, values, PSI view trait, allow-list rows), hook points | none |
| 02 | Oracle toolchain: pinned jars by checksum, member dump, probe rule sets, `oracle.sh`; generated class and visitor tables | none |
| 03 | Discovery and inventory for both API generations: providers, rule set ids, rule ids, options, `config.yml` | 01 |
| 04 | Custom-origin config parity (`severity`, `aliases`, `ignoreAnnotated`) and per-rule warnings | 01, 03 |
| 05 | PSI view: ranges, text, children, synthetic nodes, class table | 01, 02 |
| 06 | PSI members and `KtTokens`, one verified row at a time | 01, 02, 05 |
| 07 | Visitor delegation table and exact recursive walker | 01, 02, 05 |
| 08 | Lowering and admission: refusal at load with location | 01, 03 |
| 09 | Evaluator core: values, dispatch, closures, stops | 01 |
| 10 | Stdlib: strings, chars, regex, collections, sequences, scope functions | 01, 09 |
| 11 | detekt 2.x API shim, reporting, engine integration, first end-to-end fixtures | 05-10 |
| 12 | UX: inventory commands, warnings, strict mode, hand-off, `init`, docs | 01, 03, 04 |
| 13 | Fixtures at scale, real-code zero-extra gate, timing | 02, 11 |
| 14 | detekt 1.x execution, own gate | 02, 08, 11 |

WP01-04 and WP12 are useful alone (precise inventory and warnings, hand-off config) and can ship in
v0.2.4. Size of the whole batch: about 11-13k lines of Rust plus tooling (inferred).

### 6.7 Risks

- **It is a second language implementation inside a linter**, to be maintained. The reduction from
  the original design removes static type inference: values carry their PSI class at run time, and
  a rule is refused wherever Kotlin's static dispatch could differ from dynamic dispatch.
- **Node text is the most used member** (197 of 309 rules), so parity rests on greenlight's node
  boundaries equalling PSI's. Existing goldens prove start positions, not end offsets. That proof is
  G1.
- **The adopter's 14 rules are unseen.** Two of their rule names suggest Gradle-script rules, which
  the first release does not run.

### 6.8 Follow-ups after v0.3.0

1. `.kts` files and `[[detekt.sets]]` runs.
2. Wider subset driven by the corpus partition's top refusal reasons (`try`, nested visitors, regex
   captures, file-path members).
3. Whitespace, comment and KDoc navigation.
4. Typed source rules over the resolver (expect 10-15 of the corpus's 65).
5. `-sources.jar` input for published rule libraries.

---

## 7. Decisions needed before implementation

1. **Order.** Batches 1-4 first as v0.2.4, then Batch 5? Or start Batch 5's WP01-04 alongside?
2. **Scripts.** The adopter likely has Gradle-script rules. Pull `.kts` support into v0.3.0 at the
   cost of a later date?
3. **detekt 1.x.** Acceptable that v0.3.0 guarantees 2.x and ships 1.x only if its oracle leg is
   green by the cut?
4. **Vendoring.** May Apache-2.0 and MIT rule sources be committed as fixtures with origin and
   notice files? Copyleft and proprietary repos stay out of tree either way.
5. **Maintainer tooling.** `kotlinc` and three detekt CLI jars fetched by checksum for oracle runs;
   CI stays JVM-free.
6. **Stale-model default.** Fail, hold typed judgement for changed modules, or keep today's
   warn-and-drop?
7. **Performance budget** for source rules on a run that takes 0.1-2.3 s today.
8. **Naming**: `[detekt] rule-sources` and `src/rulesrc/`.

## 8. Asks for the adopter

- Re-run the all-rules `fix` differential on v0.2.3 and send the per-rule residual table.
- `check --stats` output on the largest composite once timing output lands.
- For their custom rules: the `rules --sources` inventory lines (ids and refusal reasons, no source)
  and a `parity --custom` run against their detekt report.
- Their compose-rules version and how their `.editorconfig` turns `max-line-length` off.
