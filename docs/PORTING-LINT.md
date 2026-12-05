# Porting an Android lint detector to dittomark

A dittomark check reports what the lint issue of the same id reports: the same findings, on the same
lines and columns, with the same messages. A port is done when `dittomark parity` says so against the
output of lint itself.

Read `docs/PORTING.md` first for the Kotlin tree; this page is what is different for lint.

## What dittomark can and cannot know

dittomark reads source files: Kotlin, resource XML, manifests, Gradle Kotlin scripts. It has no
compiler, no classpath and no bytecode. So, per issue of the detector you are porting:

- **XML, resources, manifest**: port it. Everything lint reads there, dittomark reads.
- **Kotlin, decided by syntax and names**: port it. Where lint resolves a call or a type to check
  *which* `Log`, `Toast` or `remember` it is, go by the file's imports: `refers_to(f, b"Log",
  "android.util.Log")` is true when the file imports that class (by name, alias or `*`) or is in
  its package. A fully qualified use (`android.util.Log.d(…)`) is the other case to accept. This
  is right for code written the usual way, and that is the bar.
- **Kotlin, decided by types** (the type of an expression, an overload, a supertype from a
  library, an annotation on a library declaration, data flow through calls lint follows by
  resolving them): do not approximate. Leave that issue out of `ISSUES` and add it to `UNPORTED`
  with one line saying what it needs: `("NewApi", "needs the API database and resolved calls")`.
  A check that guesses is worse than one that is absent, because its findings fail builds.
- **Class files, images' pixels, the network, the Play SDK index**: `UNPORTED`, with the reason.
- Java sources: dittomark does not parse Java. Port the check for Kotlin and say so in the notes.

A detector often mixes these. Port the issues that can be ported and list the rest.

## The shape of a check

One file per detector, `src/rules/lint/<detector>.rs`, already generated with the detector's
issues. To implement it:

- set `IMPLEMENTED` to `true`; keep in `ISSUES` the issues you ported; move the others to
  `UNPORTED` (and delete their `static`);
- check each `RuleMeta` against the detector's `Issue.create(…)`: id, category, severity
  (`Fatal`/`Error` → `Severity::Error`, `Warning`, `Informational` → `Info`) and
  `enabledByDefault` (`default_active`);
- implement the hooks the detector's scanners correspond to (below);
- report with the issue named: `out.report(&ISSUE, node_or_elem, byte_offset, message)` or one of
  its shorthands (below).

`src/rules/lint/hardcoded_debug_mode.rs` (an attribute check) and
`src/rules/lint/duplicate_resource.rs` (two issues, one of them across files) are the worked
examples. Read both.

A check holds no per-file state (`&self`; every thread uses the one instance). What lint keeps in
fields between `beforeCheckFile` and `afterCheckFile` you recompute from the document; what it
keeps across files becomes facts (below).

### What a check can ask

In `configure(&mut self, cfg: &RuleConfig)`, once before any file:

    cfg.is_enabled(&ISSUE)      is this issue of the check on in this run (`context.isEnabled(ISSUE)`)?
                                Detectors that branch on it report differently when some issues are off.
    cfg.is_id_enabled("MissingPrefix")   is any rule of the run on, by id (another detector's issue)
    cfg.min_sdk                 minSdkVersion; `cfg.min_sdk_known` tells "not stated" (lint's -1) from 1
    cfg.target_sdk              the stated targetSdkVersion (Option)
    cfg.target_sdk()            lint's `targetSdk`: the stated one, else minSdk if stated, else None
    cfg.invalid(key, why)       an option's value is invalid: the run fails, as detekt's does
    cfg.regex(key, default)     a pattern option compiled as java.util.regex does (None + error if not)
    cfg.values_with_reason(key, default)   detekt's valuesWithReason: [(value, Option<reason>)]

The SDK levels come from `--min-sdk` / `--target-sdk` (or `[lint] min-sdk` / `target-sdk` in
`dittomark.toml`), else from the root `AndroidManifest.xml`'s `<uses-sdk>` (lint's command-line
layout). Per module, `p.module_info(file)` has the Gradle build's literal levels (below).

While files go by, `out.is_enabled(&ISSUE)` answers the same on the `Sink`, and in `finish` on the
`ProjectSink`. It is the run's configuration, not the file's: lint's `isEnabled` does not know
`lint.xml`'s ignored paths either.

### Reporting

    out.report(&ISSUE, node_or_elem, byte_offset, msg)        at an offset; the node decides suppression
    out.report_with(&ISSUE, node, off, Some(Severity::Warning), msg)   lint's `Incident.overrideSeverity`
    out.report_line_col(&ISSUE, node, line, col, msg)          an explicit 1-based line and column
                                                               (UTF-16 units), also past a line's end
    out.report_file(&ISSUE, msg)                               `Location.create(file)`: no line, no column
    out.report_elem / report_attr / report_value / report_element / report_node / report_name  (below)

A finding without a line prints as `path: severity: message`, compares with a lint `<location>` that
has no `line`, and is suppressed only by configuration (as in lint).

### Hooks

| lint | dittomark |
| --- | --- |
| `XmlScanner.appliesTo(folderType)` | `xml_kinds()` → `&[XmlKind::Layout, …]`, `ALL_RESOURCES`, `ALL_XML`, or `&[XmlKind::Manifest]` |
| `getApplicableElements()` + `visitElement` | `elements()` → names, or `ALL`; `element(f, e, out)` |
| `getApplicableAttributes()` + `visitAttribute` | `attributes()` → local names (no prefix), or `ALL`; `attribute(f, e, a, out)`; test the namespace yourself with `f.is_android(a)` |
| `visitDocument` / `beforeCheckFile` / `afterCheckFile` | `wants_xml_file()` → true; `xml_file(f, out)`, which may walk `f.elems()` itself |
| `SourceCodeScanner` (`getApplicableMethodNames`, `visitMethodCall`, `getApplicableUastTypes`, …) | `kinds()` → node kinds; `node(f, n, out)`: for a method call, ask for `K::Call` and compare `callee_name(f, n)` first, cheaply |
| a source check that needs the whole file | `wants_kt_file()` → true; `kt_file(f, out)` |
| `GradleScanner` | `gradle_kinds()`; `gradle_node(f, n, out)` over `*.gradle.kts` (Groovy scripts are not parsed). detekt rules see these files too, as scripts |
| `afterCheckRootProject`, `checkMergedProject`, partial results, the resource repository | `wants_project()` → true; `finish(p, out)` |

### XML

`f: &XmlFile`; an element is a `u32` index in document order, an attribute an `&Attr`.

    f.kind                      XmlKind of the file (Manifest, Layout, Values, …)
    f.path / f.folder() / f.stem()      "…/res/values-es/strings.xml", "values-es", "strings"
    f.root()                    the document element (Option)
    f.elems()                   every element index, in document order
    f.name(e) / f.name_str(e)   tag name
    f.parent(e)                 Option<u32>
    f.children(e)               direct child elements
    f.elem(e)                   .start (the `<`), .open_end, .content_end, .close_end, .depth, .has_child_elems
    f.attrs(e)                  &[Attr] in source order
    f.attrs_lint_order(e)       the same in the order lint's visitor meets them (sorted by qualified
                                name, `xmlns:` declarations included): use it when state carries
                                from one attribute to the next
    f.attr(e, b"name") / f.attr_str(e, b"name")         by exact name as written (with prefix)
    f.value(a) / f.value_of(e, b"name")                 the DOM's value: references decoded, a literal
                                tab or line end is a space (Cow: borrowed unless something changed)
    f.text_content(e)           `getTextContent()`: decoded, CDATA unwrapped, child elements' text in
    f.text_nodes(e)             the text and CDATA children (`TextNode { start, end, cdata }`);
                                `f.node_value(&n)` is its `getNodeValue()`
    f.element_location(e)       lint's `getElementLocation(e)` (see the table)
    f.line_col(off)             lint's line and column of an offset (UTF-16 columns)
    f.ns_uri(e, prefix) / f.attr_ns_uri(e, a) / f.attr_uri(e, uri, local) / f.tools_attr(e, local)
                                namespaces as declared (`TOOLS_URI`, `ANDROID_URI`, `AUTO_URI`)
    f.dom_local_name(a)         None for an unprefixed attribute (the DOM's `localName` is null)
    f.doc.encoding              the file's encoding as lint decoded it (`XmlEncoding`)
    f.android(e, b"id") / f.android_str(e, b"id")       the android: attribute with this local name
    f.attr_ns(e, b"app", b"layout_constraintTop_toTopOf")
    f.attr_name(a) / f.local(a) / f.prefix(a) / f.attr_value(a) / f.is_android(a)
    a.name_start, a.name_end, a.value_start, a.value_end     byte offsets
    f.content(e) / f.text(e)    raw text between the tags / the same, trimmed. Entities are NOT decoded:
                                prefer `text_content` / `text_nodes` for what lint's detectors read.
    f.line_of(offset)           1-based line
    f.doc.comments              (start, end) byte ranges of `<!-- … -->` texts

Namespaces: `f.is_android(a)`, `f.android(e, X)` go by the conventional prefix. Where lint asks by
namespace (`getAttributeNS(TOOLS_URI, X)`), use `f.attr_uri(e, TOOLS_URI, X)` / `f.tools_attr(e, X)`
(whatever prefix the file binds it to), `f.ns_uri(e, prefix)`, `f.attr_ns_uri(e, a)`. An attribute
without a prefix is in no namespace and its DOM local name is null (`f.dom_local_name(a)` is None);
lint's visitor dispatches it by its whole name.

lint's DOM, not the bytes: `f.value(a)` is `attr.value` (references decoded; a literal tab, line
end or `\r\n` is one space); `f.text_content(e)` is `getTextContent()`; `f.text_nodes(e)` are the
element's text and CDATA children (`node_value(n)` is `getNodeValue()`). They borrow unless decoding
changes something. lint does not analyse a file its parser rejects (not well-formed: `--` in a
comment, an unbound prefix, a duplicate attribute, …); the engine skips such files entirely, checks
and facts. A file is decoded as lint reads it (byte order mark, the declared encoding: UTF-16 and
UTF-32 files are read); its original encoding is `f.doc.encoding` (the buffer is always UTF-8; a
file read by a byte order mark keeps a UTF-8 one at the start, which positions do not count).

Where lint reports:

| lint location | dittomark |
| --- | --- |
| `context.getLocation(element)` | `out.report_elem(&ISSUE, f, e, msg)`: the `<` |
| `getElementLocation(element)` / `context.getElementLocation(element)`, and `getLocation(element)` called on a `Context` that is not an `XmlContext` (in `afterCheckFile`) | `out.report_element(&ISSUE, f, e, msg)` (`f.element_location(e)`): the `<` if the whole element, end tag included, is on one line, else its name |
| `getElementLocation(element, attribute = X)` | the attribute's location if present, else as above |
| `context.getNameLocation(element)` | `out.report(&ISSUE, e, f.elem(e).name_start, msg)` |
| `context.getLocation(attribute)` | `out.report_attr(&ISSUE, e, a, msg)`: start of the attribute's name |
| `context.getValueLocation(attribute)` | `out.report_value(&ISSUE, e, a, msg)`; exact line/column (the name's line when the value starts on a later one): `f.value_line_col(a)` with `report_line_col` |
| `context.getLocation(textNode)` | `f.text_location(&node)` → `TextPos { line, col, off }`: past the first `>` after the previous sibling element or comment (else the parent's start), then past the value's leading white space; report with `out.report_line_col(&ISSUE, e, pos.line, pos.col, msg)` |
| `context.getLocation(textNode, begin, end)` | `f.text_location_at(&node, byte_index_in_node_value)` (counts decoded characters: a `&#10;` makes a new line) |
| `Location.create(file)` | `out.report_file(&ISSUE, msg)` (in `finish`: `out.report_file(&ISSUE, file, msg)`): no line |
| `Location.create(file, contents, start, end)` | `out.report(&ISSUE, e, byte_offset, msg)`: lines end at `\n` |
| a resource folder (`Location.create(folder)`) | in `finish`: `out.report_dir(&ISSUE, dir, msg)` with `dir = p.dir_of(file)` (or any `FileKind::Dir` entry of `p.files`): the folder, no line |

Columns are UTF-16 units (an emoji is two); a byte order mark is not counted; `\r\n` files number
like `\n` files. In a file with lone `\r` line ends, lint's DOM positions (elements, attributes,
text) count `\r` as a line end and its offset-based ones do not; dittomark follows the offset-based ones.

Check the column in the oracle; when it differs, the location kind is the usual reason.

Resource helpers (in the prelude, from `rules/android.rs`): `parse_ref(b"@string/x")` →
`ResRef { theme, create, package, ty, name }`, exactly lint's `ResourceUrl.parse` (type and package
in either order, unknown types rejected, the name not validated); `resource_name("a.b.png")` →
`a.b` (`SdkUtils.fileNameToResourceName`, `.9.png` aware); `value_type(f, e)` (the resource type a
values element defines); `split_folder("values-es-rMX")`; `locale_of(config)`;
`language_of(locale)`; `field_name(name)` (`a.b` → `a_b`); `java_trim` (Java's `String.trim`);
`quantity_bit`, `QUANTITIES`. `XmlKind::Interpolator` is `res/interpolator*` (a check that lists
`XmlKind::Other` gets those files too, as it did before the kind existed).

Suppression (`tools:ignore`, `<!--suppress Id -->`, `@SuppressLint`/`@Suppress`, `lint.xml`, test
sources being skipped) is the engine's business: report everything, about the right element or
node. It matches as lint does: `tools:ignore` found by the tools namespace (any prefix); ids in any
case, `all`, `AndroidLint`+id, the issue's aliases (an old id suppresses the issue that replaced
it), its category's name and the full names of its category and those above
(`Usability:Typography`, `Usability`); a value without a comma is compared untrimmed, the parts of
one with commas trimmed. A `<!--suppress Id -->` comment on the line before an element (or before
blank lines above it) suppresses in it and everything inside, matched as a whole word.

Test sources (`src/test/`, `src/androidTest/`, …) are skipped as lint skips them, except for the
issues whose scope includes `Scope.TEST_SOURCES` (`LINT_TEST_SCOPE` in `config.rs`: `CheckResult`,
`IgnoreWithoutReason`, `UnspecifiedRegisterReceiverFlag`, `UseCheckPermission`, `UseSdkSuppress`,
…), which lint runs on test sources always. A new port of such an issue adds its id there. In
lint's command-line layout (a root manifest, no Gradle build) nothing is a test source:
`src/test/pkg` is ordinary code there.

### Kotlin

As in `docs/PORTING.md`, plus, for what lint gets from resolving:

    package_name(f)                      the file's package
    imports(f)                           each import: .path, .alias, .star, .last(), .local_name()
    imported(f, b"Log")                  the fully qualified name an explicit import gives a simple name
    refers_to(f, b"Log", "android.util.Log")     can this simple name, called or read, be that declaration?
    refers_to_type(f, b"IntRange", "kotlin.ranges.IntRange")   the same for a name used as a type
    has_import(f, "androidx.compose.runtime.remember")   imported by name or `*`, or a default import
    imports_from(f, "androidx.compose.")
    DEFAULT_IMPORTS                      kotlin.*, kotlin.collections.*, … java.lang.* (JVM)

`refers_to` resolves as the compiler does (measured with kotlinc 2.4): explicit imports (by name or
alias) first, then the file's own package, then star imports, then the default imports; for a type,
the compiler's built-in classifiers (`Any`, `String`, `List`, `IntRange`, `Target`, …) come before
star imports. An aliased import (`import a.Foo as Bar`) hides `Foo` from every scope but explicit
imports: in that file `Foo` is not `a.Foo`. dittomark cannot see what other packages declare, so a star
import of another package is taken not to declare the name.

Typical translations: `visitMethodCall` on `android.util.Log#d` → `K::Call` whose callee is `d`,
inside a `K::DotQualified` whose receiver is the name `Log` with `refers_to(…)`; a constructor call
`SimpleDateFormat(…)` → `K::Call` with callee `SimpleDateFormat` and `refers_to`; a top-level
function such as Compose's `remember` → callee name plus `refers_to(f, b"remember",
"androidx.compose.runtime.remember")`; "is this function `@Composable`" → `f.has_annotation(fun,
&[b"Composable"])`; "is the receiver a `Modifier`" when that takes types → not portable.

lint reports a call at the call expression unless the detector says otherwise:
`context.getLocation(node)` for a `UCallExpression` covers the whole call *including* a
qualified receiver for some location kinds and only the name for `getNameLocation`,
`getCallLocation(call, includeReceiver, includeArguments)` is explicit. Check the column.

### Facts: checks that need more than one file

A check with `wants_project()` true can note facts while files go by and read them all in
`finish`:

    out.fact(TAG, node_or_elem, byte_offset, a, b, c, n)    // three byte strings and a u64, yours to define
    …
    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(TAG) {            // this check's facts, ordered by file path, then offset
            p.s(fact.a) / p.str(fact.a)     // the strings
            fact.n, fact.file, fact.line, fact.col
            p.path(fact.file)               // "module/src/main/res/values/strings.xml"
            p.module(fact.file)             // index into p.modules: the Gradle module the file is in
            out.report(&ISSUE, fact, msg);  // reported where the fact was noted; suppression there applies
        }
    }

The `ProjectSink` also has `report_with(&ISSUE, fact, Some(severity), msg)`, `report_at(&ISSUE,
file, line, col, msg)` (any place of any file; check `out.suppressed_at(&ISSUE, fact)` yourself if
lint would suppress there), `report_file(&ISSUE, file, msg)` and `report_dir(&ISSUE, dir, msg)`
(no line), and `is_enabled(&ISSUE)`.

Every project check may also read the shared facts, gathered from every file:

    p.core(core::RES_DEF)   a resource is defined: a = type, b = name, c = folder configuration ("es", "night", ""),
                            n = res_flags (NOT_TRANSLATABLE, FILE, INLINE_ID, plurals' quantities)
    p.core(core::RES_REF)   a resource is used (XML `@type/name`, Kotlin `R.type.name`): a = type, b = name, n = 1 if framework
    p.core(core::CLASS)     a class is declared: a = fully qualified name, b = simple name, c = supertypes' simple names, n = class_flags
    p.mentioned(b"name")    does any Kotlin code say `.name`? (never wrong when it says no)
    p.declares(b"name")     does the project's Kotlin code declare something by this name (a class,
                            object, function, property, parameter, type alias, enum entry)?
    p.declares_function(b"name")   … a function by this name? (both never wrong when they say no)
    p.core(core::GRADLE_PLUGIN / GRADLE_DEPENDENCY / GRADLE_SDK)   what build scripts say (raw)
    p.module_info(file)     the module's `ModuleInfo`: kind (Application / Library / Unknown, from
                            the plugins applied, `alias(libs.plugins.x)` resolved through the version
                            catalog, `apply false` ignored), dependencies (`project(":x")`,
                            `projects.x`; indices into p.modules, in the order written), min_sdk,
                            target_sdk, compile_sdk (literals, or `libs.versions.x.get().toInt()`)
    p.android_library       lint's command-line layout: `project.properties` says android.library=true
    p.lint_rank(file)       the file's place in lint's visiting order (below)
    p.own_lint_order(TAG) / p.core_lint_order(TAG)   facts in that order
    p.dir_of(file)          the resource folder a file is in, as a `FileKind::Dir` entry
    p.in_test_sources(file) is the file in a test source set?
    p.has_version_catalog, p.min_sdk, p.min_sdk_known, p.target_sdk, p.modules, p.files

`p.files` lists every resource folder (`FileKind::Dir`, empty ones included) and every file of a
resource folder lint would see, dot-files (`.DS_Store`) included. A file resource's `RES_DEF` fact
has no line (it is the file as a whole) and its name is `resource_name(file)`; `RES_DEF` with
`INLINE_ID` is only ever an `@+id/…` (an `@+string/x` is a reference); names and references are
read from the DOM's decoded values. Convention plugins (`id("io.element.android-library")`) are not
followed: such a module's kind is `Unknown`.

lint analyses one module at a time and merges; a check about "the project" in lint is usually
about one module (its `res` folders across source sets). Group facts by `p.module(fact.file)`
where the detector's state is per project.

Facts arrive sorted by file path, then position, then the order they were noted in (the sort is
stable), not in the order threads met the files. Path order is not lint's visiting order: lint
takes a module's source sets as the build model lists them (`main` first, then flavors, then the
build type, then tests), and in a `res` directory the folders by name (`values` before
`values-v21`, `layout` before `layout-land`), then the files. Where "the first definition lint
would have seen" matters, read the facts with `p.own_lint_order(TAG)` / `p.core_lint_order(TAG)` or
sort by `p.lint_rank(fact.file)`. Not modelled: which variant lint analyses (all source sets
count) and resources from libraries (AARs).

## Checking a port against lint itself

Make a small project per case under `tests/fixtures/lint/<detector>/<case>/` (the old layout lint's
command line reads: `AndroidManifest.xml`, `res/…`, `src/…/*.kt`), run the real lint on it, and
keep its report next to the fixture:

    cd tests/fixtures/lint/<detector>/<case>
    S=/private/tmp/claude-501/s/745839119948/scratchpad
    SDK=/Users/aglose/Library/Android/sdk
    STDLIB=/Users/aglose/.gradle/caches/modules-2/files-2.1/org.jetbrains.kotlin/kotlin-stdlib/2.4.21/c343e135bd1e7dd94b7ed76b4159068d888d09db/kotlin-stdlib-2.4.21.jar
    $S/tools/lint96 --quiet --sdk-home $SDK --compile-sdk-version 35 \
        --libraries $SDK/platforms/android-35/android.jar:$STDLIB \
        --check IssueA,IssueB --xml expected.xml .

    # from the crate root
    cargo build
    ./target/debug/dittomark parity tests/fixtures/lint/<detector>/<case> --only IssueA,IssueB \
        --lint-report tests/fixtures/lint/<detector>/<case>/expected.xml --examples

`lint96` is lint 9.6 (32.6.0-alpha02), the version of the project oracles and of the reference
source; `cmdline-tools/latest/bin/lint` is 9.4 and differs (fonts in `checkResourceFolder`, for
one). kotlin-stdlib must be on `--libraries`: without it lint resolves no standard-library call and
silently reports nothing for checks that need one. lint's command line refuses a directory with a
Gradle build file: for a check of the build scripts, write a small Android project and run
`./gradlew lint` on it (`checkOnly` the issues, `xmlReport = true`), and merge the modules'
reports into `expected.xml` with paths relative to the project.

A case whose lint run needed options keeps them in its own `dittomark.toml` beside `expected.xml`
(`[lint] check-test-sources = true`, `config = "lint.xml"`, `min-sdk`, `target-sdk`); the fixture
test reads it. One `expected.xml` per case: a second configuration is a second case.

Options that only a Gradle build has (`lint { warningsAsErrors … }`, severity lists, `abortOnError`,
`baseline`) have their cases in `tests/fixtures/lint/gradle_options/`, run by `tests/lint_options.rs`:
a small AGP project (`app/build.gradle.kts` holds the `lint { }` block; or a `dittomark.toml` states
the same options), `expected.xml` from a real `./gradlew :app:lintDebug` (its absolute paths made
relative) and `expected-exit`, that run's exit status, which dittomark's gate must reproduce.

`--check` runs only those issues (and turns on ones that are off by default). The table lists, per
issue, findings both made, those only lint made (`missed`), those only dittomark made (`extra`), and
how many of the matches agree on column (`col ok`) and message (`msg ok`). A rule is `exact` only
when all four agree; `DIFFERS (col/msg)` means every finding was found but some column or message
is off. Findings on one line are paired by column and message first, so one wrong message among
many at one place shows as one. References in the reports (`&#xe9;`, `&#xA;`) are decoded.

Write fixtures that exercise every branch of the detector that you ported: each condition that
reports, and next to it the nearest case that must not report. The detector's source comments and
its issue explanation give the cases. Keep each fixture small. Put a manifest with
`<uses-sdk android:minSdkVersion="…">` where the detector depends on the SDK level, and pass the
same to dittomark with `--min-sdk N`.

lint's own findings about your fixture that are not the issues under test do not matter (`--check`
keeps them out).

For checks that ship in a library's AAR (Compose and other androidx lint checks), lint needs the
library's classes and its `lint.jar`: both are under `~/.gradle/caches/` (search for the
artifact's AAR transform directory; `lint.jar` sits beside `classes.jar`), passed with
`--libraries <classes.jar>` and `--lint-rule-jars <lint.jar>`. If you cannot get lint to run them
on a fixture, compare against the project oracle your brief names instead, and say so.

## Shared helpers detekt rules use too

- Kotlin scripts: every `*.kts` (Gradle's included) is analysed by detekt rules as a script
  (`f.script` is true; parsed with `KtWorkspace::parse_script`). lint's Kotlin hooks see `.kt` only;
  its Gradle hooks see `*.gradle.kts`.
- Line ends: a Kotlin file's `\r\n` and lone `\r` are `\n` before lexing, as in detekt's PSI text.
- `out.at_line_col(node, line, col, msg)`: a detekt finding at an explicit position.
- `RuleConfig::values_with_reason`, `regex`, `invalid`: see "What a check can ask".
- Suppression aliases come from each rule's `aliases` configuration key (detekt 2): the default
  configuration's are `RuleMeta::aliases`; a configuration file that does not build upon the
  default has none unless it says so. `ForbiddenSuppress` is never suppressed by `@Suppress`.
  detekt reads each `@Suppress` argument's text as written, quotes removed (`"naming:X"`,
  `"detekt.X"` and a raw string name `X`; `["X"]`, `arrayOf("X")`, `"A" + "B"` name nothing), and
  only `@Suppress` / `@SuppressWarnings` written so (not `@kotlin.Suppress`).
- With a detekt configuration and no `build-upon-default-config`, only the rules the file names
  exist (`--all-rules` activates those), as in detekt 2; their defaults from detekt's default
  configuration (`excludes`, `aliases`) are absent too.
- `Regex` (in the prelude) is `java.util.regex` as detekt and lint run it: `Regex::new(p)` is
  `Pattern.compile(p)` and `Regex::with_flags(p, flags::DOTALL | flags::MULTILINE)` is
  `Pattern.compile(p, flags)` (Kotlin's `toRegex(setOf(RegexOption…))`). `matches(text)` is
  `Matcher.matches`; `contains_match`, `find` and `find_at` are `Matcher.find`, with byte offsets.
  Java's semantics hold throughout: `\w \d \s \b` and POSIX `\p{Alpha}` are ASCII unless `(?U)`;
  `(?i)` is ASCII-only unless `(?u)`; `.` and `^`/`$` know Java's line terminators; `\A \Z \z`,
  inline flags anywhere, lookbehind, backreferences, atomic groups and possessive quantifiers
  work; `\p{…}` uses JDK 21's tables. What dittomark does not support (scripts, blocks, `\X`, `\N{}`,
  `CANON_EQ`, a few emoji and ideographic properties) makes `new` return `Err`: report it with
  `cfg.invalid`. Matching allocates nothing; compile the pattern once in `configure`.

## What to hand back

The files you were assigned, the fixtures with their `expected.xml`, and for each issue: ported
or not (with the reason in `UNPORTED`), and the parity you measured. If the XML or Kotlin tree is
wrong for some input, or a helper is missing from the shared code, report it with the smallest
input that shows it; do not edit shared files.
