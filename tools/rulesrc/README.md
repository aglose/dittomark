# `tools/rulesrc/` — Oracle Toolchain for Custom detekt Source Rules (WP02)

Offline oracle tooling used to generate and verify ground-truth goldens against real
`detekt-cli` jars (`2.0.0-alpha.7`, `2.0.0-alpha.5`, and `1.23.8`). CI never runs these
scripts; CI checks Rust code against the committed goldens with no JVM. The jars are fetched
into `target/rulesrc-jars/` (ignored by git) and used only if their SHA-256 matches
`jars.sha256`; no jar, class file or build output is committed.

What the probes measured is written up in `PROBE-FINDINGS.md`. The differential gate for the 1.x
rule modules (real detekt 1.23.8 against greenlight over real trees and each module's own
snippets, plus the 1.x KDoc lexer check) is in `DIFFERENTIAL-1X.md`, its harness in
`differential-1x/`.

## Prerequisites

- JDK 17 or 21 (`JAVA_HOME`, else a Gradle-provisioned Adoptium 21, else `java` on `PATH`)
- `kotlinc` (on `PATH` or `/opt/homebrew/bin/kotlinc`)

## Commands

- **Regenerate everything in one step**:
  ```sh
  tools/rulesrc/regen-all.sh
  ```
- **Fetch / verify pinned detekt-cli jars** (checks `target/rulesrc-jars/` and
  `${DETEKT_LOCAL_JARS_DIR:-/tmp/greenlight-triage/detekt-baseline/jars}` before downloading):
  ```sh
  tools/rulesrc/fetch.sh --all
  ```
- **Generate `KtElement` hierarchy & `KtVisitor`/`DetektVisitor` delegation tables**:
  ```sh
  tools/rulesrc/gen-tables.sh
  ```
  Outputs land under `tools/rulesrc/generated/<version>/`:
  - `kt-hierarchy.json` / `kt-hierarchy.txt`
  - `visitor-chain.json` / `visitor-chain.txt`
  - `psi-utils.txt`
- **Generate the PSI members' declared return types** (`src/rulesrc/lower_types.rs`, read by
  lowering's receiver classes; `--check` exits 1 when the committed file is stale):
  ```sh
  python3 -I tools/rulesrc/gen-return-types.py [--check]
  ```
- **Dump real Kotlin PSI member goldens (`members-v1`)**:
  ```sh
  tools/rulesrc/members-dump.sh --corpus
  tools/rulesrc/members-dump.sh --version 1.23.8 path/to/File.kt
  tools/rulesrc/members-dump.sh --diff-versions path/to/File.kt
  ```
- **Run the semantic probe rule sets across all three detekt versions**:
  ```sh
  tools/rulesrc/run-probes.sh
  ```
  Outputs land under `tests/fixtures/rulesrc/_probe/<version>/` (main probe) and
  `tests/fixtures/rulesrc/_probe/<version>/config/` (configuration probe: `severity`, `aliases`,
  `ignoreAnnotated`, `excludes`, `@Suppress` by set, `--all-rules`). `PROBES=main` or
  `PROBES=config` runs one of the two.
- **Differential gate at scale** (the admitted rules of every corpus module against the real
  detekt over Element X, the fixtures, local trees and each module's own tests):
  `tools/rulesrc/differential/`, run and results in `tools/rulesrc/DIFFERENTIAL.md`.
- **Generate `expected.xml` + `baseline.xml` for any custom rule fixture**:
  ```sh
  tools/rulesrc/oracle.sh --version 2.0.0-alpha.7 tests/fixtures/rulesrc/<name>
  ```
