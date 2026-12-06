# Known gaps

What dittomark does not yet do as detekt 2.0.0-alpha.7 and lint 9.6 do, kept current as work lands.
`dittomark rules --unported` lists the issues that are not ported at all (they need types or the
compiled classes) with the reason for each; this file is about the ones that are.

The risks come first. An over-report (dittomark reports something the real tool does not) breaks
a pull request for no reason; a miss only lets something through that the deep tier (the real
tools, run off the pull request path) still catches.

## Over-report risks

- **Java sources.** dittomark does not parse Java. Three lint checks can report where a Java file
  holds the answer: DefaultUncaughtExceptionDelegation (`uncaught_exception_handler.rs`),
  CredentialManagerMisuse (`credential_manager_misuse.rs`) and MissingClass for classes
  declared only in Java (`missing_class.rs`). Fix: list `.java` files as project facts (path,
  module, declared classes) and have project checks stay silent where Java may decide.
- **Command-line layout manifests.** Outside Gradle, dittomark checks manifests below the root with
  the root's SDK levels; lint checks only the root project, or each top-level subproject with
  its own levels (12 extra findings in one probe). Gradle builds are not affected.
- **Gradle settings dittomark cannot evaluate.** lint checks see only the projects
  `settings.gradle(.kts)` includes. When the includes are not string literals (a loop, a list
  variable, a settings plugin) or a `projectDir` line is not `project("…").projectDir =
  file("…")` (or `File("…")`) with double quotes, every directory with a build script counts as a
  project, so a left-over module the settings leave out is still checked. A `src/` folder of a
  directory that is no project is left out either way.
- **`<uses-sdk>` values with spaces.** `" 34"` is trimmed by dittomark and not by lint.
- **app_links_valid.rs** could report a split that lint drops when lint's manifest merger
  crashes (not modelled).
- **ExifInterface** (lint-kt-08): 12 known differences from lint on adversarial input, not yet
  sorted into misses and over-reports.
- **lint-kt-05 suspects**: hardware_id, service_cast and firebase_analytics have suspected
  over-reports, unmeasured (their review is deferred).
- **Gradle script checks** (`gradle_dsl.rs`): a script that declares its own `String.invoke`
  makes lint read `"name"("group:artifact:1.+")` differently; dittomark still reads it as
  Gradle's.
- **LintImpl checks** (`lint_detector.rs`): a bad URL written twice in one detector is reported
  where it is first written, which assumes lint visits the class in that order.

## Findings lost coming from an earlier alpha

Some rules that an earlier 2.0 alpha runs without a classpath run only with type resolution in
alpha.7, so dittomark does not port them. A project that moves its pull-request gate from such an
alpha to dittomark loses their findings silently.

- **UnusedParameter** (on by default). alpha.6 reports unused function parameters with no
  classpath; alpha.7 reports none.

This is the only such rule between alpha.6 and alpha.7: of the rules both releases have, it is the
only one that gained detekt's `RequiresAnalysisApi` marker, and on dittomark's detekt fixtures
alpha.6, with no classpath, reports no other rule that `dittomark rules --unported` lists as needing
type resolution. Releases before alpha.6 were not checked.

The deep tier covers it: import a real detekt report (`[import]` in `dittomark.toml`) made by a
run that includes the rule, which for alpha.7 means one with type resolution. Following an earlier
alpha's defaults is [issue #2](https://github.com/aglose/dittomark/issues/2); as decided there, it
covers only the rules dittomark implements, so it does not bring these back.

## Reviews not done

Every port is exact on its fixtures and on the HomeSafe and Element X oracles. On top of that,
most ports went through an adversarial pass: an agent wrote inputs meant to break the rule, ran
the real tool on them and fixed what differed. To save cost, these ports have not had that pass
yet:

lint-kt-01..05, lint-kt-08, lint-kt-09, lint-kt-11..15; lint-xml-1..4; lint-gradle;
lint-androidx-misc; lint-layout-a11y-text; lint-layout-perf; lint-layout-structure;
lint-typography-encoding; lint-drawables-misc; and the three library batches
(lifecycle/activity/fragment, other androidx, third-party). Nor have the later `build.gradle.kts`
checks (`gradle_dsl.rs`), the LintImpl checks and RecyclerView.

Fixtures named `gap-*` record inputs where dittomark is known to miss findings (never to add
them); the fixture test allows misses there and nothing else.

## Engine

- No Fatal severity: lint's Fatal issues are reported as Error.
- XML elements are dispatched by full tag name; lint matches local names. lint abandons a file's
  whole XML visit when one detector throws (modelled only in app_links).
- `ns_uri` returns the `xmlns` value undecoded (lint decodes entities).
- The root manifest's `<uses-sdk>` is read under the literal `android:` prefix, not by namespace.
- The module model lacks manifestPlaceholders, resValue and external dependencies (rules that
  need the latter, like LogNotTimber, gate on it privately); no version-catalog API;
  `in_test_sources` is wrong in the command-line layout.
- `XmlFile::stem()` cuts at the first dot.
- `@SuppressLint` without its import suppresses in dittomark and not in lint 9.6.
- The Gradle-path main target SDK has no command-line lint oracle (lint's CLI refuses Gradle
  layouts); it was checked against `./gradlew lint` on HomeSafe only.
- MergeMarker scans manifest and resource XML; lint also scans Gradle scripts and .properties.
- Rule packs: in a declaration pattern that lists no modifier or annotation (`fun $F($$$)`,
  `class $C`, `val $V = $_`), the name hole binds the modifier list of a declaration that has one,
  so `where`, `report` and the message see that instead of the name.
- lint's source sets are taken to be `<project>/src/<set>/`: a source folder a build adds from
  elsewhere (`java.srcDir("../shared/src/main/java")`, `res.srcDirs("legacy/src/res")`) is not
  seen by lint checks (detekt rules still see it).

## Parser

- On invalid code only: `::Exception()` and a catch with two parameters recover differently from
  the compiler.
- `psi_start` binds no comment before a script's first declaration, nor a plain comment after a
  byte-order mark.

## Configuration and reports

- RuleConfig accepts option types detekt rejects; parity with a partial `--detekt-config` runs
  rules the config does not name.
- detekt trims messages in its checkstyle report; rules whose message can end in white space
  must trim themselves.
- `[detekt] config-version = "2.0.0-alpha.5"` follows alpha.5's default configuration (the rule set
  each rule's settings are read from and `@Suppress` by set name, which rules are on by default,
  alpha.5's `maxDestructuringEntries` of 3) as well as alpha.5's rule behaviour for
  `UnusedPrivateProperty` (no "only used as constructor parameter" report; non-`val`/`var`
  constructor parameters checked as `Constructor parameter ... is unused.`) and `UnusedParameter`
  (skipped on constructor parameters; syntactic per-function reference check). Rules alpha.5 does
  not have (`EqualsWithHashCodeUseSameFields`, `OneTopLevelClassOrObjectPerFile` among the ported
  ones) do not run. Any other rules whose own behaviour changed between alpha.5 and alpha.7 still
  behave as in alpha.7. alpha.6, other alphas and detekt 1.x are not supported. `dittomark rules`
  lists alpha.7's rule sets and defaults whatever the version.
- The YAML reader (rule packs, detekt configurations) does not read a `|` or `>` block scalar that
  is a list item, and silently drops what follows it in that list.
- An imported report's absolute path outside the root loses its leading `/` and is reported under
  that path, though the import means to skip it.

## Importing baselines (`baseline --import`)

- **detekt signatures** come from the node a rule reports about (`Finding::node`), or the leaf or
  other node it names with `Sink::sig_span` / `sig_node` (`tok()` names its token). A rule that
  reports about one element and takes the entity from another needs one of those calls, else its
  entries match nothing and are listed as such. On a project of 4,457 files and 23,911 entries
  all but one match; the one is a `MaxLineLength` entry whose element is an expression with the
  comment after it. Findings imported from a detekt report have no node: their entries stay
  unmatched.
- **detekt** looks a finding up by file *name* in the module's baseline, so does dittomark; a
  module is the nearest directory with a `build.gradle[.kts]` from the baseline's, else the
  baseline's own.
- **lint** is matched on id, exact message and path only. lint's tolerance for messages that
  changed between versions (`sameMessage`) and an issue's second and later locations are not
  modelled.
- **ktlint** paths are read relative to the module, then to the root; an absolute path is
  reduced against the root.
- Entries for rules found only in a deep-tier report (`[import]`) are kept pending, not matched
  to the imported findings.

## Code to consolidate

Not wrong, but copied: three private Compose helper modules; `uast_visits` vs `uast_times`
(about ten rules should move to the latter); the resolution helpers in hardware_id.rs;
`handler::Hierarchy`; FolderConfiguration in three files; string literal helpers in
bidirectional_text.rs and string_auth_leak.rs; `value_type` in android.rs is not
`ResourceType.fromXmlTag`; WrongCommentType keeps a private KDoc lexer on purpose (lint lexes
KDoc code spans differently from detekt; 7 in 30,000 random comments still differ).

## lint's options (`src/lintopts.rs`)

Measured against `./gradlew lintDebug` (AGP 9.6.0-alpha02); fixtures in `tests/fixtures/lint/gradle_options`.

- Options set anywhere but the literal statements of a module's `lint { }` block in its
  `build.gradle.kts` are not seen: a convention plugin, `buildSrc`, `subprojects { }`, a Groovy
  script, a value from a variable (dittomark warns about the last). State them under `[lint]`.
- A module that is not covered by `checkDependencies` is judged by its own options, as its own lint
  task does. A module covered by one (its `project(":x")` dependencies, transitively) is judged by
  its own options with that module's flags laid over them, as that module's task does; the module's
  own task would report the same files with the module's options only, which dittomark does not
  also report. Flags are `warningsAsErrors`, `abortOnError` and so on; whether `disable`, the
  severity lists and `lint.xml` of a covering module apply to the dependencies' files was only
  checked for `lint.xml`, `warningsAsErrors` and the baseline.
- `lintConfig` is read as a `lint.xml` after the module's own; where lint puts it relative to the
  `lint.xml` of the directories above is not known.
- The baseline matches on issue, file and message; lint also normalises some quotes in messages,
  which dittomark does not. Entries that match nothing (lint's `LintBaselineFixed`) are not reported.
- `checkOnly` was checked with severity lists only; with a `lint.xml` severity it is untested.
- A finding a check reports with its own severity (`Incident.overrideSeverity`) and no option
  naming the issue keeps it; whether lint lets `lint.xml` override it was not measured.
- `<option>` elements of `lint.xml` are still not read.
