# Probe findings: how detekt runs a plugin's rules (1.23.8, 2.0.0-alpha.5, 2.0.0-alpha.7)

Every answer below is **measured**: read from the outputs real detekt wrote for the probe rule sets
in `tools/rulesrc/probe/`, committed under `tests/fixtures/rulesrc/_probe/<version>/`. Regenerate
with `tools/rulesrc/run-probes.sh` (JDK 17 or 21, `kotlinc`; the jars are fetched by checksum).
Where something was not measured, it says so.

Toolchain of the committed run: `kotlinc-jvm 2.2.0`, Java 17.0.11, the three `detekt-cli-*-all.jar`
of `jars.sha256`. Inputs: `probe/src/FileA.kt`, `probe/src/FileB.kt` (main probe) and
`probe/config-src/` (configuration probe, section 8).

| Output | Run |
| --- | --- |
| `expected.xml`, `baseline.xml` | project config (`detekt1.yml` / `detekt2.yml`), no `--build-upon-default-config` |
| `expected-build-upon-default.xml` | the same, with `--build-upon-default-config` |
| `expected-empty.xml` | an empty project config (`empty.yml`) |
| `expected-empty-build-upon-default.xml` | the empty config, with `--build-upon-default-config` |
| `expected-no-config.xml` | no `--config` at all |
| `config/expected.xml`, `config/baseline.xml` | configuration probe (`config1.yml` / `config2.yml`) |
| `config/expected-all-rules.xml` | the same, with `--all-rules` |

All runs pass `--disable-default-rulesets` and `--base-path` (the probe directory).

## 1. Compiling a rule module against the CLI jar

`kotlinc -jvm-target 17 -Xskip-metadata-version-check -cp detekt-cli-<ver>-all.jar` compiles both
probe modules of each generation (1.x API against 1.23.8; 2.x API against alpha.5 and alpha.7), and
the CLI loads the jar with `--plugins`. No other dependency is needed.

## 2. Visit order (`ProbeVisitOrder`)

Identical in all three versions, on `FileB.kt` (`class SecondFileClass { fun secondFun() = 0 }`):

```
preVisit; visit:before; visitKtFile:before;
visitClass:before(SecondFileClass); visitClassOrObject:before(SecondFileClass); visitNamedDeclaration:before(SecondFileClass);
visitNamedFunction:before(secondFun); visitNamedDeclaration:before(secondFun);
visitNamedDeclaration:after(secondFun); visitNamedFunction:after(secondFun);
visitNamedDeclaration:after(SecondFileClass); visitClassOrObject:after(SecondFileClass); visitClass:after(SecondFileClass);
visitKtFile:after; visit:after; postVisit
```

- `preVisit`, then `visit` (whose `super.visit` calls `visitKtFile` through `accept`), then
  `postVisit`; a report made after `super.visit` returns is kept (`afterVisit=visit:after`).
- Each element goes to the most specific `visit*` method; its default body delegates up the
  `KtVisitor` chain (`visitClass` → `visitClassOrObject` → `visitNamedDeclaration` → …), and the
  children are visited from the bottom of that chain, inside every `before`/`after` pair.
- KDoc: on `FileA.kt`, `visitKtElement` sees `KDocLink([helperCall])` and `KDocName(helperCall)`
  and no other KDoc element (`KDoc`, `KDocSection` and `KDocTag` are not `KtElement`s): the walk
  enters KDoc comments.

## 3. Pruning (`ProbePrune`)

All three versions: `visitClass` without `super.visitClass(klass)` on `class Pruned` visits nothing
inside it (`visited:shouldNotVisit` is never reported). On `class Kept`, reports made before and
after `super.visitClass` come in the order made: `before-super:Kept`, `visited:shouldVisit`,
`after-super:Kept` (1.23.8 and alpha.5 write the report in that order; alpha.7's checkstyle report
is sorted, section 9).

## 4. `Entity` locations and baseline signatures (`ProbeEntities`)

Locations are the same in all three versions (`FileA.kt`):

| Element | `Entity.from(element)` | `Entity.atName(element)` | `Entity.from(element.nameIdentifier)` |
| --- | --- | --- | --- |
| `class Outer`, KDoc on lines 5-7, name on line 8 | 5:1 (the KDoc) | 8:7 | 8:7 |
| `val prop`, `//` comment on line 9, name on line 10 | 9:5 (the comment) | 10:9 | 10:9 |
| `fun method`, KDoc on lines 12-14, name on line 15 | 12:5 (the KDoc) | 15:9, twice (a duplicate report is kept) | 15:9 |
| `helperCall(x) { it + 1 }` (a call) | 16:9 | | |
| unnamed `companion object`, KDoc on line 20 | 20:5 (the KDoc) | 20:5 (no name: the element) | (none) |
| `companion object NamedComp` on line 39 | 39:5 | 39:22 | 39:22 |
| the file (`Entity.from(file)`) | 1:1 | | |

So `Entity.from` starts at the element's PSI text range, which takes in a KDoc or a leading `//`
comment bound to the declaration.

Baseline IDs (`baseline.xml`; detekt keeps one entry per distinct ID):

| | 1.23.8 | 2.0.0-alpha.5 and alpha.7 |
| --- | --- | --- |
| Form | `Rule:File.kt$signature` | `Rule:File.kt:signature` |
| a file entity | `ProbeStateful:FileA.kt$com.example.probe.FileA.kt` | `ProbeStateful:FileA.kt:com.example.probe.FileA.kt` |
| a function | `ProbeEntities:FileA.kt$Outer$fun method(x: Int): Int` | `ProbeEntities:FileA.kt:Outer$fun method: Int` |
| a function without parameters | `ProbePrune:FileA.kt$Kept$fun shouldVisit(): Int` | `ProbePrune:FileA.kt:Kept$fun shouldVisit: Int` |

The other signatures are the same in both generations: `Outer`, `Outer$Outer`, `Outer$prop`,
`Outer$method`, `Outer$Companion`, `Outer$// Leading line comment on prop val prop: String =
"hello"`, `Outer$helperCall(x) { it + 1 }`, `WithNamedCompanion$NamedComp`,
`WithNamedCompanion.NamedComp$NamedComp`, `Kept`. (Which entity form produced which signature is
inferred from the element, since the baseline is deduplicated.)

## 5. One rule instance per file; `KtFile.name` (`ProbeStateful`)

- A fresh rule instance per file in all three versions: a field counting `visitKtFile` calls is 1
  on `FileA.kt` and 1 on `FileB.kt`, and the list of files seen holds only the current one.
- `KtFile.name`: the **absolute path** in 1.23.8, the **base name** (`FileB.kt`) in alpha.5 and
  alpha.7. `KtFile.virtualFilePath`: the absolute path in all three, in 1.23.8 with one more
  leading `/` (the light virtual file's path, `"/" + name`): a one-rule module reporting
  `name=[${file.name}] vf=[${file.virtualFilePath}]` over `/private/tmp/…/src/A.kt` printed
  `name=[/private/tmp/…/src/A.kt] vf=[//private/tmp/…/src/A.kt]` on 1.23.8 and
  `name=[A.kt] vf=[/private/tmp/…/src/A.kt]` on alpha.5 and alpha.7. The path is the input made
  absolute and normalized (`toAbsolutePath().normalize()`), symbolic links not resolved.

## 6. Activation, the module's `config/config.yml`, options and severity

The module ships `config/config.yml` (`ProbeRuleSet: active: true`, every probe rule
`active: false` except `ProbeDefaultInactive: active: true`; `ProbeBundledOption` has
`bundledOpt: 'from-bundled-config'`). The project config turns the probe rules on, but names
neither `ProbeDefaultInactive` nor `ProbeNoBundledEntry`, and gives `ProbeBundledOption` no
`bundledOpt`. All three versions behave alike:

| Run | `ProbeDefaultInactive` (on only in `config.yml`) | `ProbeBundledOption`'s option | `ProbeNoBundledEntry` (in neither) |
| --- | --- | --- | --- |
| project config | does not run | `from-code-default` | does not run |
| project config + `--build-upon-default-config` | runs | `from-bundled-config` | does not run |
| empty config | does not run (nothing runs) | | does not run |
| empty config + `--build-upon-default-config` | runs (and nothing else) | | does not run |
| no `--config` | runs (and nothing else) | | does not run |

- A plugin's rule is **off unless a configuration in effect says `active: true`**.
- The module's `config/config.yml` is in effect with `--build-upon-default-config` or with no
  `--config` at all, never otherwise; the project's file wins over it, key by key.
- Options: with `strOpt`, `intOpt`, `boolOpt`, `listOpt` (`by config(…)`) and `rawKey`
  (`config.valueOrDefault(…)`) in the project config, the rule sees the project's values
  (`str=project-str int=99 bool=true list=p1|p2 raw=project-raw`); with none anywhere, the code's
  default.
- Severity in the checkstyle report: default `warning` in 1.23.8, `error` in alpha.5 and alpha.7;
  `severity: warning` under the rule gives `warning` (section 8 has the rule-set level).

## 7. Empty 1.x message (`ProbeEmptyMessage`, 1.23.8 only)

`report(CodeSmell(issue, Entity.from(file), ""))` is written with the issue's description as the
message (`Issue description fallback text`).

## 8. Configuration keys detekt reads for a plugin's rule (configuration probe)

`probe/config1` (1.x) and `probe/config2` (2.x): rule set `CfgSet` (`active: true`,
`severity: info`) with eight rules that each report every class of `config-src/` at its name, and
rule set `CfgSet2` with no `active` key. alpha.5 and alpha.7 report the same findings.

| Key / form | 1.23.8 | alpha.5 and alpha.7 |
| --- | --- | --- |
| `severity:` under the rule set only | the rule's findings are `info` | `info` |
| `severity: warning` under the rule, `info` under the set | `warning` (the rule's wins) | `warning` |
| no `severity:` anywhere (`CfgSet2`) | `warning` | `error` |
| `aliases: ['CfgAliasName']`, `@Suppress("CfgAliasName")` | **the run fails**: `Rule.getAliases` casts the list to `Set` (`ClassCastException`); so `config1.yml` leaves the key out | suppressed |
| `override val defaultRuleIdAliases = setOf("CfgDefaultAliasName")`, `@Suppress("CfgDefaultAliasName")` | suppressed | (no such member in 2.x) |
| `ignoreAnnotated: ['CfgSkip']`, `@CfgSkip class Annotated` | not reported | not reported |
| `excludes: ['**/Excluded.kt']` | no finding in `Excluded.kt` | no finding in `Excluded.kt` |
| `@Suppress("CfgSet:CfgClassReporter")` | that rule suppressed, others not | the same |
| `@Suppress("CfgSet")` | every rule of `CfgSet` suppressed, `CfgSet2`'s not | the same |
| rule set without `active`, rule `active: true` (`CfgSet2`) | runs | runs |
| `--all-rules`, a rule the configuration does not name (`CfgNotConfigured`) | **runs** | **does not run** |

Not measured: `--all-rules` on a rule the configuration names with `active: false` or without
`active`; `--all-rules` together with `--build-upon-default-config`; `includes`.

## 9. Report order

1.23.8 and alpha.5 write the checkstyle report's errors file by file, not sorted by position
(within a file, in the order the rules ran and reported). alpha.7 sorts them by file, then line,
column, rule id and message (inferred: every line of the three alpha.7 reports fits that key).

## 10. A provider listed in the other generation's services file

A copy of `probe/config2` (2.x API) whose services file is renamed to
`META-INF/services/io.gitlab.arturbosch.detekt.api.RuleSetProvider`, run by alpha.7 with
`config2.yml`: detekt does not load the provider, and the run fails on configuration validation
(`Property 'CfgSet' is misspelled or does not exist`). Not kept as a probe output; to repeat it,
copy `probe/config2`, rename the file and run `oracle.sh --version 2.0.0-alpha.7 --rules COPY
--src probe/config-src --config probe/config2.yml --out-xml OUT --no-baseline probe`. The other
direction (a 1.x provider in `dev.detekt.api.RuleSetProvider`, run by 1.23.8) was not measured.
