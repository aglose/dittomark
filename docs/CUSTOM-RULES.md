# Writing your own rules

dittomark runs detekt's rules, Android lint's checks and compose-rules out of the box. A project's own
rules come in three forms, from the simplest to the most powerful. All three are rules like the
built-in ones: they run in the same single pass over each file, are suppressed the same way
(`@Suppress("Id")`, `tools:ignore="Id"`), share the one baseline, and report in the same formats.

Rules you already ship as detekt plugin jars or lint check jars don't have to be ported first:
they can keep running in detekt and lint, with their reports fed to dittomark
([section 4](#4-rules-you-already-have-as-jars)).

| | Rule pack (YAML) | Rust rule crate | Plugin (shared library) |
| --- | --- | --- | --- |
| Like | detekt's configurable rules, Konsist tests | detekt / lint rules compiled into the tool | detekt plugins, lint `lint.jar`s |
| Written in | Kotlin code patterns + conditions | Rust, the API the built-in rules use | Rust, the same API |
| Change takes effect | next run, no build | rebuild the `dittomark` binary | rebuild the plugin, not dittomark |
| Can see | one file at a time | everything: tree, tokens, comments, XML, project facts | one file at a time |
| Cost per run | patterns are tried only on nodes of the pattern's own kind | same as built-in rules | one extra parse of the files the plugin asks for |

## 1. Rule packs

A rule pack is a YAML file. Point dittomark at it in `dittomark.toml` (`rules = ["dittomark/rules.yml"]`) or
with `--rules FILE` on the command line. `dittomark test-rules FILE` runs the examples every rule
carries.

```yaml
pack: ElementXRules        # the rule set: `@Suppress("ElementXRules")` silences the whole pack
version: 1.0.0
rules:
  - id: RunCatchingNotAllowed
    message: Use `runCatchingExceptions` or `tryOrNull` instead of `runCatching`.
    severity: error          # error | warning (default) | info
    any: ["runCatching($$$)", "mapCatching($$$)"]
    tests:
      match: ["fun f() { runCatching { x() } }"]
      no-match: ["fun f() { runCatchingExceptions { x() } }"]

  - id: ByPreferencesDataStoreNotAllowed
    message: Use `PreferenceDataStoreFactory.create(name)` instead of `by preferencesDataStore(...)`.
    kind: [PropertyDelegate]
    regex: "^by preferencesDataStore"
    excludes: ["**/DefaultPreferencesDataStoreFactory.kt"]
```

These two rules are Element X's own detekt plugin (`tests/detekt-rules`), rewritten. On a fixture
of hits and near misses they report exactly what detekt with the compiled plugin reports
(`tests/fixtures/custom/element-x`).

### Kotlin rules: patterns

A pattern is Kotlin with holes. `$NAME` is any one node (an expression, a name, a type, a statement,
an argument); `$$$NAME` is any run of siblings (arguments, parameters, statements, members);
`$_` and `$$$` are holes without a name. A name used twice must match the same text both times.

| Pattern | Matches |
| --- | --- |
| `runCatching($$$)` | every call of `runCatching`, whatever its arguments, type arguments or trailing lambda |
| `$X.mapCatching($$$)` | the same, on a receiver (`$X` is the receiver) |
| `$X == null` | comparisons with `null` (on the right) |
| `$X == $X` | comparing something with itself |
| `@Composable fun $F($$$)` | composable functions, any modifiers, parameters, return type and body |
| `@Composable fun $F($$$) { $$$ }` | the same, with a block body only |
| `LaunchedEffect(Unit) { $$$ }` | a `LaunchedEffect` keyed on `Unit` |
| `val $V = mutableStateOf($$$)` | properties initialised with `mutableStateOf` |
| `try { $$$ } catch ($E: $T) { }` | empty catch blocks |
| `val $A = $_` then a new line, then `use($A)` | the two statements in a row |

The pattern is parsed by dittomark's own Kotlin parser and means what the same text means in a file.
It is matched node by node and token by token, ignoring layout and comments. A declaration in a
pattern matches leniently: what it leaves out (modifiers, annotations, a return type, a body) may
be anything, and the modifiers it lists must be among the target's. Everything else matches
exactly.

One limit: where a declaration pattern lists no modifier or annotation (`fun $F($$$)`, `class $C`,
`val $V = $_`) and the declaration has one, the hole for its name binds the modifier list
(`private`, `@Deprecated("x")`) instead. A `where`, `report` or message on that hole then goes
wrong. To select declarations by name, use `kind:` with `name:` (below).

Instead of a pattern, a rule may select nodes by kind: `kind: [PropertyDelegate]`, with `regex:`
(found anywhere in the node's text), `name:` (a regex the whole of a declaration's name must match)
and `annotated: [Composable]`.
The node kinds are the names of `K` in `src/kotlin/syntax.rs` (`Fun`, `Class`, `Call`,
`DotQualified`, `Property`, …); `dittomark dump File.kt` prints a file's tree with them.

### Conditions

| Key | Meaning |
| --- | --- |
| `where:` | per hole: `X: "[a-z].*"` (a regex its whole text must match), or `X: { regex, not-regex, kind: [..], refers-to: "fq.Name", matches: <condition> }` |
| `inside:` / `not-inside:` | an enclosing node (any ancestor) does / does not satisfy a condition |
| `has:` / `not-has:` | a node inside the match does / does not satisfy a condition |
| `not:` | the matched node must not also satisfy this (or any of this list) |
| `report: X` | report at hole `X` instead of at the start of the match |
| `files:` / `excludes:` | globs on the file path, on top of the project's own |
| `active: false` | off unless turned on (`--only`, or a pack override) |

A condition is a pattern (a string), a list of conditions (any of them), or a map whose keys must
all hold: `pattern`, `any`, `kind`, `annotated`, `name`, `regex`, `not`.

`refers-to: android.util.Log` checks what a name stands for, going by the file's imports and
package (dittomark does not resolve types): `Log` imported from `android.util`, or written as
`android.util.Log`, refers to it; `Log` imported from elsewhere does not.

A name a condition or `report` uses must be a hole of every pattern of the rule; otherwise loading
the pack fails, rather than the rule silently never firing.

### Messages

`$NAME` in a message is replaced by the text the hole matched, whitespace folded and long text
shortened. XML rules have `$ELEMENT`, `$ATTRIBUTE`, `$VALUE` and `$MISSING`.

### XML rules

```yaml
  - id: NoHardcodedTextColor
    language: xml
    folders: [layout]              # manifest, layout, values, drawable, menu, xml, navigation, …
    element: "*"                   # or a tag name
    attribute: android:textColor   # report at this attribute when present …
    value: "^#"                    # … and its value matches
    message: Use a color resource instead of `$VALUE`.
  - id: ImageNeedsDescription
    language: xml
    folders: [layout]
    element: ImageView
    missing: [android:contentDescription, android:importantForAccessibility]
    message: "`$ELEMENT` has none of: $MISSING."
```

### Recipes for common shapes

Three shapes that many in-house rules have. The pack below passes `dittomark test-rules`; change
the names and keep an example of each hit and near miss. Write a multi-line example as one
double-quoted string with `\n`: a `- |` block in a list is not read, and the rules after it are
dropped.

```yaml
pack: TeamRules
version: 1.0.0
rules:
  # A forbidden call on a class: `Log.d(...)`, imported or written in full.
  - id: NoAndroidLog
    message: Use `Timber` instead of `Log.$METHOD`.
    severity: error
    pattern: "$LOG.$METHOD($$$)"
    where:
      LOG: { refers-to: android.util.Log }
      METHOD: "v|d|i|w|e|wtf"
    tests:
      match:
        - "import android.util.Log\nfun f() { Log.d(\"tag\", \"message\") }"
        - "fun f() { android.util.Log.e(\"tag\", \"message\", error) }"
      no-match:
        - "import com.example.Log\nfun f() { Log.d(\"tag\", \"message\") }"
        - "import android.util.Log\nfun f() { Log.isLoggable(\"tag\", 3) }"

  # A forbidden top-level function.
  - id: NoRunBlocking
    message: Make the caller `suspend` instead of using `runBlocking`.
    severity: error
    pattern: "$CALL($$$)"
    where:
      CALL: { refers-to: kotlinx.coroutines.runBlocking }
    excludes: ["**/src/test/**"]
    tests:
      match:
        - "import kotlinx.coroutines.runBlocking\nfun f() { runBlocking { load() } }"
        - "import kotlinx.coroutines.*\nfun f() { runBlocking<Int> { 1 } }"
      no-match:
        - "fun f() { runBlocking { load() } }"

  # A forbidden import: a package, with star and `as` imports.
  - id: NoGsonImport
    message: Use kotlinx.serialization, not Gson.
    severity: error
    kind: [ImportDirective]
    regex: '^import\s+com\.google\.gson\.'
    tests:
      match: ["import com.google.gson.Gson", "import com.google.gson.*", "import com.google.gson.Gson as Json"]
      no-match: ["import kotlinx.serialization.json.Json", "import com.google.gsonfire.GsonFireBuilder"]

  # An annotation required on some declarations: classes picked by name.
  - id: ViewModelNeedsHiltViewModel
    message: A ViewModel needs `@HiltViewModel`.
    severity: error
    kind: [Class]
    name: ".*ViewModel"
    not:
      - { annotated: [HiltViewModel] }
      - "abstract class $_"
      - "sealed class $_"
      - "enum class $_"
      - "annotation class $_"
      - "interface $_"
    tests:
      match:
        - "class HomeViewModel : ViewModel()"
        - "@Deprecated(\"old\") internal class HomeViewModel(val repo: Repo) : ViewModel()"
      no-match:
        - "@HiltViewModel class HomeViewModel @Inject constructor() : ViewModel()"
        - "abstract class BaseViewModel : ViewModel()"
        - "sealed class StateViewModel : ViewModel()"
        - "interface HasViewModel"
        - "class HomeViewModelTest"
```

What these cannot do:

- **Types.** "No `!!` on a platform type", "no `toString()` on a `ByteArray`" or "every subclass of
  `ViewModel`, direct or not" need the compiler. Matching by name, or by the supertype as written,
  is an approximation; where that is not good enough, leave the rule in detekt or lint (section 4).
- **A top-level function written in full.** `NoRunBlocking` goes by the file's imports, so
  `kotlinx.coroutines.runBlocking { }` in a file that does not import it is not reported. In a file
  that does, a method of the same name (`repo.runBlocking()`) is reported too.
- **Where the original reports.** A selector rule such as `ViewModelNeedsHiltViewModel` reports at
  the start of the declaration (its first annotation or modifier), not at its name, and its message
  cannot quote the name.

For a plain ban on imports, detekt's `ForbiddenImport`, which dittomark runs, needs no pack. A pack
rule that replaces one of your own should be compared with the original's report
(`dittomark parity . --rules FILE --detekt-report detekt.xml --only RuleId --examples`, or
`--lint-report`).

### Keeping packs up to date

A pack is a file in the repository, versioned with the code it checks: a change to a rule goes
through review like any other change, and takes effect on the next run, with no build. A pack
shared between repositories can live in its own repository (as a submodule, or fetched by CI at a
pinned tag); `version:` is shown by `dittomark rules`. A rule added to a pack with existing violations
goes into the baseline (`dittomark baseline`) like any new built-in rule.

## 2. Rust rule crates

For a rule that needs more than patterns (state across a class, arithmetic, several files), write
it as the built-in rules are written: implement `dittomark::rules::KtRule` (Kotlin) or
`dittomark::rules::LintCheck` (XML, Gradle, project-wide facts) in a crate that depends on `dittomark`,
and build a `dittomark` binary that includes it:

```rust
// src/main.rs of your crate
fn main() {
    std::process::exit(dittomark::cli::run_with(std::env::args().collect(), |registry| {
        registry.kt.push(Box::new(my_rules::NoGlobalScope::default()));
        registry.checks.push(Box::new(my_rules::LayoutNaming::default()));
    }));
}
```

The API, the tree, its mapping to the Kotlin compiler's PSI, and how to check a rule against the
original tool are in `docs/PORTING.md` and `docs/PORTING-LINT.md`; 300-odd built-in rules under
`src/rules/` are worked examples. Updating is a dependency bump (`dittomark = "0.x"`) and a rebuild.

## 3. Plugins

A plugin is a Rust rule crate built as a shared library that dittomark loads at start, as detekt
loads plugin jars and lint loads a library's `lint.jar`: the plugin can be rebuilt and shipped
without rebuilding dittomark. In the plugin crate (`crate-type = ["cdylib"]`, `dittomark` as a
dependency), write rules exactly as for a Rust rule crate and export them in one line:

```rust
dittomark::export_plugin!("my-rules", "1.0.0", |registry| {
    registry.kt.push(Box::new(NoGlobalScopeLaunch::default()));
});
```

Load it with `plugins = ["libs/libmy_rules.dylib"]` in `dittomark.toml` (or `--plugin PATH`). Its rules
read their options from the detekt-style configuration under their rule set and id, run in the
same pass as everything else, and are suppressed, baselined and reported like dittomark's own.
`examples/example_plugin.rs` is a complete plugin; `tests/plugin.rs` loads it.

The interface (`src/plugin.rs`, version 1) is deliberately small and owns no memory layout but
its own: dittomark gives the plugin a file (its path and bytes), the plugin parses it with its own
copy of dittomark's parser, runs its rules, and calls back with each finding (rule, byte offset or
line and column, message). Nothing about dittomark's tree crosses the boundary, so a plugin built
against one dittomark keeps working with the next that speaks version 1; a plugin of another version
is refused rather than guessed at. The cost is one more parse of each Kotlin file the plugin's
rules run on, a few milliseconds on a large project. Plugins work on macOS and Linux (dittomark's
Linux release is dynamically linked for this reason).

## 4. Rules you already have as jars

A large set of detekt rules (`detektPlugins(...)`) or lint checks (`lintChecks(...)`) takes time to
port. dittomark cannot load the jars, but it can take their findings: run detekt and lint for those
rules only, away from the pull-request path (on the main branch, nightly or in a merge queue), and
feed the reports to dittomark. All findings then share one baseline and one gate.

This keeps the JVM run. It moves it off the pull request, and with it the news of a violation: those
rules are checked where that job runs, not by dittomark's pull-request check.

### detekt rule sets

With the CLI, at the detekt version your rules are built against:

```bash
java -jar detekt-cli-VERSION-all.jar --input . --base-path "$PWD" \
  --disable-default-rulesets --plugins team-rules.jar \
  --config config/detekt/detekt.yml \
  --report checkstyle:build/reports/detekt-custom.xml \
  --fail-on-severity never
```

- A plugin rule runs only if it is turned on, by the jar's own `config/config.yml` or by `--config`.
  Otherwise the report is empty and nothing says why.
- Rules that need type resolution (`RequiresAnalysisApi`; `@RequiresTypeResolution` in 1.x) do not
  run like this. Add `--analysis-mode full --classpath …`, or use the Gradle tasks with type
  resolution.
- detekt 1.x calls the report `xml` and has no `--fail-on-severity`: don't let its exit status stop
  the job.

With the Gradle plugin, switch on a property that only that job passes (`-PcustomRulesOnly`):

```kotlin
if (providers.gradleProperty("customRulesOnly").isPresent) {
    detekt {
        disableDefaultRuleSets = true   // the `detektPlugins` rules stay
        ignoreFailures = true
    }
}
```

Keep the checkstyle (XML) report on, and use no detekt baseline for this run (the plugin picks up
`detekt-baseline.xml` by default: move it away).

### lint check jars

In each module's `android { lint { … } }`, list the issue ids (as in `lint-baseline.xml`'s `id=`,
not the detectors' class names):

```kotlin
lint {
    if (providers.gradleProperty("customRulesOnly").isPresent) {
        checkOnly += listOf("MyIssueId", "MyOtherIssueId")
        abortOnError = false
        // no baseline here
    } else {
        baseline = file("lint-baseline.xml")
    }
}
```

Then `./gradlew lintDebug -PcustomRulesOnly` writes `build/reports/lint-results-debug.xml` in the
module. Leave `xmlReport` and `absolutePaths` on, as they are by default. A project that lint's
command line can read (no Gradle build files) can use
`lint --lint-rule-jars team-lint.jar --check MyIssueId,MyOtherIssueId --xml lint-custom.xml .` instead.

### One baseline, one gate

In the same job, on the same checkout, hand dittomark the reports:

```bash
dittomark check . \
  --import-detekt build/reports/detekt-custom.xml \
  --import-lint app/build/reports/lint-results-debug.xml
```

`[import]` in `dittomark.toml` does the same on every run:

```toml
[import]
detekt = ["build/reports/detekt-custom.xml"]
lint = ["app/build/reports/lint-results-debug.xml"]
```

Name every report (one per module, say): there are no globs, and a file that does not exist is
skipped without a word. With the flags, only the job that passes them reads reports; with the table,
so does a local run that finds an old report under `build/`.

- **Ids, places and messages are the report's.** Custom ids need no declaring. dittomark's settings
  (`include`, `[lint] disable`, `lint.xml`, `--only`) do not filter imported findings; set the rules
  up in detekt and lint. Anything else in a report, such as lint's own `LintError`, is imported too.
- **Only errors fail the check.** A new imported finding the report calls a warning is printed but
  does not fail `dittomark check`. Custom lint checks are often warnings: raise the ones that should
  block (`<issue id="MyIssueId" severity="error" />` in `lint.xml`).
- **The report must be of the files being checked.** A finding is recognised by the text of the line
  the report points at. With a report from an older commit, lines have moved: baselined findings come
  back as new, in the wrong places. So don't hand a nightly run's reports to a pull-request check.
  Its paths must also lie under the checked root (absolute, or relative to it, as `--base-path`
  makes them); a report made in a checkout at another path does not match.
- **Move the old baselines over once.** dittomark does not read `lint-baseline.xml` or
  `detekt-baseline.xml` as baselines (`dittomark baseline --import` takes their entries over, for the
  rules dittomark runs and the findings of its own; see the README), and a tool run with its baseline
  on leaves those findings out of the report. Run the JVM step above without them, then
  `dittomark baseline . --baseline dittomark-baseline.txt` with the same reports. Don't list an old
  baseline under `[import]`: its entries would count as current findings after they are fixed.
- **Without the reports**, as on the pull request, the baseline's imported entries are counted as
  "no longer found". That alone does not fail the check, unless it runs with `--strict`. Don't
  rewrite the baseline there, whatever that message suggests: `dittomark baseline` without the
  reports drops those entries, and the next run with reports calls them all new.

When you later port one of these rules, keep its id (its baseline entries still match where the port
reports the same lines) and take it out of the JVM run.
