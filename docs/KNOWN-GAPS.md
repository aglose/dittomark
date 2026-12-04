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
- **`<uses-sdk>` values with spaces.** `" 34"` is trimmed by dittomark and not by lint.
- **app_links_valid.rs** could report a split that lint drops when lint's manifest merger
  crashes (not modelled).
- **ExifInterface** (lint-kt-08): 12 known differences from lint on adversarial input, not yet
  sorted into misses and over-reports.
- **lint-kt-05 suspects**: hardware_id, service_cast and firebase_analytics have suspected
  over-reports, unmeasured (their review is deferred).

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
run that includes the rule, which for alpha.7 means one with type resolution. `[detekt] version`
(see "Earlier detekt releases") follows an earlier alpha's defaults only for the rules dittomark
implements, so it does not bring these back.

## Reviews not done

Every port is exact on its fixtures and on the HomeSafe and Element X oracles. On top of that,
most ports went through an adversarial pass: an agent wrote inputs meant to break the rule, ran
the real tool on them and fixed what differed. To save cost, these ports have not had that pass
yet:

lint-kt-01..05, lint-kt-08, lint-kt-09, lint-kt-11..15; lint-xml-1..4; lint-gradle;
lint-androidx-misc; lint-layout-a11y-text; lint-layout-perf; lint-layout-structure;
lint-typography-encoding; lint-drawables-misc; and the three library batches
(lifecycle/activity/fragment, other androidx, third-party).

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
  `in_test_sources` is wrong in the command-line layout; lint.xml `<option>`s are not read.
- `XmlFile::stem()` cuts at the first dot.
- `@SuppressLint` without its import suppresses in dittomark and not in lint 9.6.
- The Gradle-path main target SDK has no command-line lint oracle (lint's CLI refuses Gradle
  layouts); it was checked against `./gradlew lint` on HomeSafe only.
- MergeMarker scans manifest and resource XML; lint also scans Gradle scripts and .properties.
- Rule packs: in a declaration pattern that lists no modifier or annotation (`fun $F($$$)`,
  `class $C`, `val $V = $_`), the name hole binds the modifier list of a declaration that has one,
  so `where`, `report` and the message see that instead of the name.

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
- The YAML reader (rule packs, detekt configurations) does not read a `|` or `>` block scalar that
  is a list item, and silently drops what follows it in that list.
- An imported report's absolute path outside the root loses its leading `/` and is reported under
  that path, though the import means to skip it.

## Earlier detekt releases

`[detekt] version` (2.0.0-alpha.4, .5 or .6) follows that release's default configuration: which
rules exist, which are on by default, and option defaults (`src/detekt_version.rs`, compared with
detekt's `default-detekt-config.yml` at each tag). It does not follow the rest:

- Rule code that changed in alpha.7 reports as alpha.7's does. Ported rules whose code differs,
  compared at the tags: ComplexCondition (on by default; up to alpha.6 it counts the `&&` and
  `||` in the text of the condition's longest binary expression, string contents included,
  where alpha.7 counts the operators), RedundantVisibilityModifier (off by default; alpha.7 also
  reports `internal` on a constructor of an `internal` class, an over-report for earlier
  releases), ForbiddenImport (alpha.7 matches a star import as `java.util.*`, earlier releases
  as `java.util`) and OutdatedDocumentation (alpha.7 reports each mismatch separately and
  ignores tags that name `override` constructor properties; alpha.4 and .5 also do not recover
  tags that an inline code span swallows).
- Rule sets are alpha.7's: settings under an earlier rule set for the rules alpha.7 moved to
  `standard-library` (`performance: ForEachOnRange`) are not read (issue #1).
- Checked against a real detekt alpha.6 (`tests/fixtures/detekt-version`); alpha.4 and .5 only
  through their default configuration, which is alpha.6's without two options of unported rules.
- Releases before alpha.4 (renamed rules and options) and detekt 1.x are not supported.

## Code to consolidate

Not wrong, but copied: three private Compose helper modules; `uast_visits` vs `uast_times`
(about ten rules should move to the latter); the resolution helpers in hardware_id.rs;
`handler::Hierarchy`; FolderConfiguration in three files; string literal helpers in
bidirectional_text.rs and string_auth_leak.rs; `value_type` in android.rs is not
`ResourceType.fromXmlTag`; WrongCommentType keeps a private KDoc lexer on purpose (lint lexes
KDoc code spans differently from detekt; 7 in 30,000 random comments still differ).
