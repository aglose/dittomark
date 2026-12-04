# Trying lintel on another repository

A checklist for the first run of lintel on a repository other than HomeSafe, once lintel is
feature complete. Work through it in order; each step says what to record. The aim is to answer
three questions with evidence: does lintel report what the repository's own detekt and lint jobs
report, how much faster is it, and can it replace those jobs on pull requests.

## 0. Before you start: is lintel feature complete?

Do not start until all of these hold on lintel's `main`:

- [ ] `lintel rules` shows no stub left: every detekt rule that runs without type resolution, every
      compose-rules rule, and every lint issue that can be decided from source is implemented;
      every other lint issue is listed as not ported, with its reason (`lintel rules --unported`).
- [ ] `scripts/verify.sh` is green: every fixture and every project oracle exact (missed 0, extra
      0, columns and messages equal).
- [ ] Every port has been through the adversarial second pass, or the ones that have not are
      accepted as they are (`docs/KNOWN-GAPS.md`, "Reviews not done"), and no over-report risk
      listed there applies to this repository (a Java module, a non-Gradle layout, ...).
- [ ] Custom rules work in all three forms (YAML packs, Rust rule crates, plugins); see
      `docs/CUSTOM-RULES.md`.
- [ ] A release exists: a `v*` tag has built the binaries (`gh release list --repo aglose/lintel`).
      (Not needed for a trial: a CI job can build lintel from a pinned commit and cache the
      binary, as HomeSafe's `lintel` job does.)
- [ ] HomeSafe runs lintel in CI as a pull-request gate, and it has been green for a week of
      pull requests.

## 1. Pick the repository

- [ ] Kotlin/Android, with detekt and/or Android lint already running in CI. That is the
      comparison; a repository without them can try lintel, but can't measure it.
- [ ] Record the versions it uses, because lintel reproduces specific ones:
  - detekt: lintel follows **2.0.0-alpha.7** (and compose-rules 0.6.8, which is built for
    alpha.6). A repository on detekt 1.x has renamed rules and option keys; note them, since
    each difference will show up in step 4.
  - AGP / lint: lintel follows lint **9.6** (AGP 9.6). Older lint has fewer checks and a few
    different messages.
  - Plugins: detekt plugins (compose-rules, its own rules), and lint checks from libraries
    (`lint.jar` in AARs: Compose, lifecycle, …) and from the repository (`lintChecks project(...)`).
- [ ] Record how big it is: Kotlin files and lines, resource XML files, modules
      (`lintel check . --no-baseline --stats --quiet` prints the counts).

## 2. Measure what it costs today

- [ ] From CI history: the durations of the detekt job and the lint job over the last 10–20 runs
      (median, min, max).

      gh run list --repo OWNER/REPO --workflow CI --limit 20 --json databaseId,conclusion
      gh run view RUN_ID --repo OWNER/REPO --json jobs --jq '.jobs[] | [.name, .startedAt, .completedAt] | @tsv'

- [ ] Locally, cold, the way CI runs them: a fresh clone, dependencies already downloaded,
      then `./gradlew <detekt task> --no-daemon --no-build-cache --no-configuration-cache` and the
      same for the lint task, three times each; record wall time. `bench/cold.sh` in lintel does
      exactly this (on a scratch clone: it deletes `build/`, `.gradle/` and `.kotlin/`).
- [ ] The target: lintel's wall time at most 10% of the detekt and lint jobs' combined.

## 3. Install and configure lintel

- [ ] Get the binary: `gh release download vX.Y.Z --repo aglose/lintel --pattern 'lintel-<target>.tar.gz'`
      (or build it: `cargo build --release` in a clone of lintel).
- [ ] Write `lintel.toml` at the repository root from what its build already says:
  - `include` / `exclude`: the source sets its detekt task checks (its `detekt { source = … }`),
    plus `**/res/**/*.xml` and `**/AndroidManifest.xml` for lint.
  - `[detekt] config`: its detekt YAML, unchanged; `build-upon-default-config` as its build sets it.
  - `[lint] config`: its `lint.xml`; `min-sdk` (and `target-sdk`) from its Gradle files;
    `check-test-sources` if its lint options turn that on.
  - Its custom detekt rules and repository lint checks: list them for step 9.
- [ ] `lintel check . --no-baseline --stats` runs without errors. Record the time and the
      count of findings.

## 4. Check fidelity against the real tools on this repository

- [ ] Make the oracles: the real tools' reports, every finding, no baseline.
  - detekt: its own task with the baseline removed (or the detekt CLI with its config and
    plugins), checkstyle XML report.
  - lint: its lint task with the baseline removed (`lint { baseline = … }` commented out, in a
    scratch clone), XML report; with several modules, merge the per-module reports' `<issue>`s
    into one file.
- [ ] Compare:

      lintel parity . --detekt-report detekt.xml --examples --all
      lintel parity . --lint-report lint-results.xml --examples --all

- [ ] Every rule lintel implements is `exact`. For each one that `DIFFERS`:
  - reduce the difference to the smallest Kotlin or XML file that shows it;
  - run the real tool on it to confirm;
  - add it as a fixture in lintel (`tests/fixtures/…`, with the real tool's `expected.xml`) and
    fix the rule or the parser until `scripts/verify.sh` is green again;
  - file it in lintel's issues if it can't be fixed now.
- [ ] Record the rules marked `not implemented` that had findings. These need types: they are
      the deep tier (step 8).
- [ ] Record the parity table (rules compared, exact, findings matched / missed / extra) for the
      write-up.

## 5. Move the baseline

- [ ] `lintel baseline . --baseline lintel-baseline.txt` records today's findings.
- [ ] The counts agree with the repository's own detekt and lint baselines for the rules lintel
      runs (a mismatch means step 4 is not done).
- [ ] `lintel check .` exits 0 on the default branch.
- [ ] Introduce a known violation on a branch (a magic number, a hard-coded string in a layout);
      `lintel check .` reports it, and only it.

## 6. Measure lintel

- [ ] Cold on a CI runner: a job that checks out the repository, downloads lintel and runs
      `lintel check . --stats`; record the step's duration and lintel's own timing over several
      runs.
- [ ] Locally, cold and warm (`lintel check . --stats`, five runs).
- [ ] Compare with step 2. Record the table: tool, job wall time, lintel wall time, ratio.

## 7. Run it in CI next to the existing jobs (shadow mode)

- [ ] The lintel repository is private, so the job needs read access to its releases:
  - create a fine-grained personal access token with read access to `aglose/lintel`'s contents
    and store it in the repository as the secret `LINTEL_TOKEN`;
  - to use the action itself (`uses: aglose/lintel@vX.Y.Z`), allow it in `aglose/lintel` →
    Settings → Actions → General → Access: "Accessible from repositories owned by the user".
- [ ] Add the job, not required at first. Either from a release, with the action:

      lintel:
        runs-on: ubuntu-latest
        timeout-minutes: 5
        steps:
          - uses: actions/checkout@v4
          - uses: aglose/lintel@vX.Y.Z
            with:
              version: vX.Y.Z
              token: ${{ secrets.LINTEL_TOKEN }}

      or built from a pinned commit and cached under it (no release needed; one cold build per
      commit, a cache restore after that): copy the `lintel` job of HomeSafe's
      `.github/workflows/ci.yml`. Keep the job out of the required checks while it shadows.

- [ ] For a week or ~20 pull requests, compare each pull request's lintel annotations with its
      detekt and lint results. Any finding one reports and the other doesn't is a step-4 bug.

## 8. Split the fast gate from the deep tier

- [ ] Make lintel the required pull-request check.
- [ ] Keep the real detekt (with type resolution) and lint running where time matters less: on
      `main`, nightly, or in a merge queue. Upload their XML reports as artifacts.
- [ ] Feed those reports to lintel (`[import]` in `lintel.toml`), so findings of checks that need
      types meet the same baseline and gate.

## 9. Custom rules

- [ ] Port the repository's own detekt rules and lint checks: as a YAML rule pack where patterns
      can express them, otherwise as a Rust rule crate or plugin.
- [ ] Each one is exact against the original on a fixture (`lintel parity` with the original's
      report), and its examples pass (`lintel test-rules`).

## 10. Write it up

- [ ] Versions (repository, detekt, AGP, lintel), size of the codebase.
- [ ] The timing table from step 6 against step 2.
- [ ] The parity table from step 4, and what stayed in the deep tier, with reasons.
- [ ] Every lintel bug found, with its fixture and fix (or open issue).
- [ ] Recommendation: replace, shadow longer, or stop, and why.

## Exit criteria

Stop and go back to lintel if any of these happens: a rule lintel implements differs from the
original on this repository and can't be fixed quickly; lintel misses a finding the existing jobs
catch on a real pull request; or lintel is not at least 10× faster than the jobs it replaces.
