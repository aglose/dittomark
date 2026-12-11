# WP02 Probe Findings (`detekt 2.0.0-alpha.7`, `2.0.0-alpha.5`, `1.23.8`)

This document records the measured answers to every detekt runtime/semantic question from
`tools/rulesrc/probe/` (`tests/fixtures/rulesrc/_probe/<version>/`).

> Status: Populate exact measured lines after running `tools/rulesrc/run-probes.sh` on JDK 21.

## 1. Compile classpath assumption

- Can `kotlinc -cp detekt-cli-<ver>-all.jar` compile custom rule modules for all three versions?
  - `2.0.0-alpha.7`: _(pending run)_
  - `2.0.0-alpha.5`: _(pending run)_
  - `1.23.8`: _(pending run)_

## 2. Visit order, `preVisit`/`visit`/`postVisit`, and KDoc descent (`ProbeVisitOrder`)

- Exact event sequence on `FileB.kt` (`preVisit`, `visit:before`, `visitKtFile`, `visitClass`, `visitClassOrObject`, `visitNamedDeclaration`, `visitNamedFunction`, `postVisit`, `visit:after`):
  - `2.0.0-alpha.7`: _(see `tests/fixtures/rulesrc/_probe/2.0.0-alpha.7/expected.xml`)_
  - `2.0.0-alpha.5`: _(see `tests/fixtures/rulesrc/_probe/2.0.0-alpha.5/expected.xml`)_
  - `1.23.8`: _(see `tests/fixtures/rulesrc/_probe/1.23.8/expected.xml`)_
- KDoc elements observed by `visitKtElement` on `FileA.kt`:
  - _(pending run)_

## 3. Traversal pruning (`ProbePrune`)

- Omitting `super.visitClass(klass)` on `class Pruned` suppresses `visitNamedFunction` for `shouldNotVisit`.
- Calling `super.visitClass(klass)` between two reports on `class Kept` emits `before-super`, then `visited:shouldVisit`, then `after-super`.
  - Measured across all three versions: _(pending run)_

## 4. `Entity` locations, duplicate reports, and baseline signatures (`ProbeEntities`)

| Element | Form | 2.0.0-alpha.7 (line:col & baseline ID) | 2.0.0-alpha.5 | 1.23.8 |
| --- | --- | --- | --- | --- |
| `class Outer` (with KDoc) | `Entity.from(klass)` | _(pending)_ | _(pending)_ | _(pending)_ |
| `class Outer` (with KDoc) | `Entity.atName(klass)` | _(pending)_ | _(pending)_ | _(pending)_ |
| `class Outer` (with KDoc) | `Entity.from(nameIdentifier)` | _(pending)_ | _(pending)_ | _(pending)_ |
| `val prop` (with `//` comment) | `Entity.from` / `atName` / `from(nameId)` | _(pending)_ | _(pending)_ | _(pending)_ |
| `fun method` (with KDoc) | `Entity.from` / `atName` / duplicate / `from(nameId)` | _(pending)_ | _(pending)_ | _(pending)_ |
| unnamed `companion object` (with KDoc) | `Entity.from` / `atName` | _(pending)_ | _(pending)_ | _(pending)_ |
| named `companion object NamedComp` | `Entity.from` / `atName` / `from(nameId)` | _(pending)_ | _(pending)_ | _(pending)_ |
| `helperCall(x) { ... }` | `Entity.from(call)` | _(pending)_ | _(pending)_ | _(pending)_ |

## 5. Instance-per-file & `KtFile.name` / `virtualFilePath` (`ProbeStateful`)

- Does detekt create a fresh rule instance per file, or share one instance across `FileA.kt` and `FileB.kt`?
  - `2.0.0-alpha.7`: _(pending)_
  - `2.0.0-alpha.5`: _(pending)_
  - `1.23.8`: _(pending)_
- Exact shape of `KtFile.name` and `KtFile.virtualFilePath`:
  - _(pending)_

## 6. Activation, bundled `config/config.yml`, options, and severity (`ProbeOptions`, `ProbeDefaultInactive`, `ProbeBundledOption`, `ProbeNoBundledEntry`)

- Does bundled `config/config.yml` apply **without** `--build-upon-default-config`?
  - `2.0.0-alpha.7`: _(compare `expected.xml` vs `expected-build-upon-default.xml` & `expected-empty.xml` vs `expected-empty-build-upon-default.xml`)_
  - `2.0.0-alpha.5`: _(pending)_
  - `1.23.8`: _(pending)_
- `by config(...)` and `valueOrDefault` option values & Checkstyle XML `severity` attribute:
  - _(pending)_

## 7. Empty 1.x `CodeSmell` message (`ProbeEmptyMessage`, 1.23.8 only)

- Checkstyle XML `message` attribute when `CodeSmell(issue, entity, "")` is reported:
  - `1.23.8`: _(pending)_
