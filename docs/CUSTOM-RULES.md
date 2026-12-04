# Writing your own rules

dittomark runs detekt's rules, Android lint's checks and compose-rules out of the box. A project's own
rules come in three forms, from the simplest to the most powerful. All three are rules like the
built-in ones: they run in the same single pass over each file, are suppressed the same way
(`@Suppress("Id")`, `tools:ignore="Id"`), share the one baseline, and report in the same formats.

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

Instead of a pattern, a rule may select nodes by kind: `kind: [PropertyDelegate]`, with `regex:`
(on the node's text), `name:` (a regex on a declaration's name) and `annotated: [Composable]`.
The node kinds are the names of `K` in `src/kotlin/syntax.rs` (`Fun`, `Class`, `Call`,
`DotQualified`, `Property`, …); `dittomark dump File.kt` prints a file's tree with them.

### Conditions

| Key | Meaning |
| --- | --- |
| `where:` | per hole: `X: "^[a-z]"` (a regex on its text), or `X: { regex, not-regex, kind: [..], refers-to: "fq.Name", matches: <condition> }` |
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
