# Porting an Android lint detector to lintel

A lintel check reports what the lint issue of the same id reports: the same findings, on the same
lines and columns, with the same messages. A port is done when `lintel parity` says so against the
output of lint itself.

Read `docs/PORTING.md` first for the Kotlin tree; this page is what is different for lint.

## What lintel can and cannot know

lintel reads source files: Kotlin, resource XML, manifests, Gradle Kotlin scripts. It has no
compiler, no classpath and no bytecode. So, per issue of the detector you are porting:

- **XML, resources, manifest**: port it. Everything lint reads there, lintel reads.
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
- Java sources: lintel does not parse Java. Port the check for Kotlin and say so in the notes.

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
  its shorthands.

`src/rules/lint/hardcoded_debug_mode.rs` (an attribute check) and
`src/rules/lint/duplicate_resource.rs` (two issues, one of them across files) are the worked
examples. Read both.

A check holds no per-file state (`&self`; every thread uses the one instance). What lint keeps in
fields between `beforeCheckFile` and `afterCheckFile` you recompute from the document; what it
keeps across files becomes facts (below).

### Hooks

| lint | lintel |
| --- | --- |
| `XmlScanner.appliesTo(folderType)` | `xml_kinds()` → `&[XmlKind::Layout, …]`, `ALL_RESOURCES`, `ALL_XML`, or `&[XmlKind::Manifest]` |
| `getApplicableElements()` + `visitElement` | `elements()` → names, or `ALL`; `element(f, e, out)` |
| `getApplicableAttributes()` + `visitAttribute` | `attributes()` → local names (no prefix), or `ALL`; `attribute(f, e, a, out)`; test the namespace yourself with `f.is_android(a)` |
| `visitDocument` / `beforeCheckFile` / `afterCheckFile` | `wants_xml_file()` → true; `xml_file(f, out)`, which may walk `f.elems()` itself |
| `SourceCodeScanner` (`getApplicableMethodNames`, `visitMethodCall`, `getApplicableUastTypes`, …) | `kinds()` → node kinds; `node(f, n, out)`: for a method call, ask for `K::Call` and compare `callee_name(f, n)` first, cheaply |
| a source check that needs the whole file | `wants_kt_file()` → true; `kt_file(f, out)` |
| `GradleScanner` | `gradle_kinds()`; `gradle_node(f, n, out)` over `*.gradle.kts` (Groovy scripts are not parsed) |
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
    f.attr(e, b"name") / f.attr_str(e, b"name")         by exact name as written (with prefix)
    f.android(e, b"id") / f.android_str(e, b"id")       the android: attribute with this local name
    f.attr_ns(e, b"app", b"layout_constraintTop_toTopOf")
    f.attr_name(a) / f.local(a) / f.prefix(a) / f.attr_value(a) / f.is_android(a)
    a.name_start, a.name_end, a.value_start, a.value_end     byte offsets
    f.content(e) / f.text(e)    raw text between the tags / the same, trimmed. Entities are NOT decoded.
    f.line_of(offset)           1-based line
    f.doc.comments              (start, end) byte ranges of `<!-- … -->` texts

Namespaces go by the conventional prefix: `android:` is the Android namespace, `app:` res-auto,
`tools:` tools. Where the detector asks `getAttributeNS(ANDROID_URI, X)`, use `f.android(e, X)`.

Where lint reports:

| lint location | lintel |
| --- | --- |
| `context.getLocation(element)`, `getElementLocation(element)` | `out.report_elem(&ISSUE, f, e, msg)`: the `<` |
| `context.getNameLocation(element)` | `out.report(&ISSUE, e, f.elem(e).name_start, msg)` |
| `context.getLocation(attribute)` | `out.report_attr(&ISSUE, e, a, msg)`: start of the attribute's name |
| `context.getValueLocation(attribute)` | `out.report_value(&ISSUE, e, a, msg)`: first character inside the quotes |
| `getElementLocation(element, attribute = X)` | the attribute's location if present, else the element's |
| `context.getLocation(textNode)` | `out.report(&ISSUE, e, f.elem(e).open_end, msg)` (lint points at the start of the text node, whitespace included) |
| `Location.create(file)` | `out.report(&ISSUE, u32::MAX, 0, msg)` |

Check the column in the oracle; when it differs, the location kind is the usual reason.

Resource helpers (in the prelude, from `rules/android.rs`): `parse_ref(b"@string/x")` →
`ResRef { theme, create, package, ty, name }`; `value_type(f, e)` (the resource type a values
element defines); `split_folder("values-es-rMX")`; `locale_of(config)`; `language_of(locale)`;
`field_name(name)` (`a.b` → `a_b`); `quantity_bit`, `QUANTITIES`.

Suppression (`tools:ignore`, `@SuppressLint`, `lint.xml`, test sources being skipped) is the
engine's business: report everything, about the right element or node.

### Kotlin

As in `docs/PORTING.md`, plus, for what lint gets from resolving:

    package_name(f)                      the file's package
    imports(f)                           each import: .path, .alias, .star, .last(), .local_name()
    imported(f, b"Log")                  the fully qualified name an explicit import gives a simple name
    refers_to(f, b"Log", "android.util.Log")     can this simple name be that declaration?
    has_import(f, "androidx.compose.runtime.remember")
    imports_from(f, "androidx.compose.")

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

Every project check may also read the shared facts, gathered from every file:

    p.core(core::RES_DEF)   a resource is defined: a = type, b = name, c = folder configuration ("es", "night", ""),
                            n = res_flags (NOT_TRANSLATABLE, FILE, INLINE_ID, plurals' quantities)
    p.core(core::RES_REF)   a resource is used (XML `@type/name`, Kotlin `R.type.name`): a = type, b = name, n = 1 if framework
    p.core(core::CLASS)     a class is declared: a = fully qualified name, b = simple name, c = supertypes' simple names, n = class_flags
    p.mentioned(b"name")    does any Kotlin code say `.name`? (never wrong when it says no)
    p.has_version_catalog, p.min_sdk, p.modules, p.files

lint analyses one module at a time and merges; a check about "the project" in lint is usually
about one module (its `res` folders across source sets). Group facts by `p.module(fact.file)`
where the detector's state is per project.

Facts arrive sorted (by file path, then position), not in the order threads met the files, so
"the first definition lint would have seen" is the first in that order.

## Checking a port against lint itself

Make a small project per case under `tests/fixtures/lint/<detector>/<case>/` (the old layout lint's
command line reads: `AndroidManifest.xml`, `res/…`, `src/…/*.kt`), run the real lint on it, and
keep its report next to the fixture:

    cd tests/fixtures/lint/<detector>/<case>
    export JAVA_HOME="/Users/aglose/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home"
    SDK=/Users/aglose/Library/Android/sdk
    $SDK/cmdline-tools/latest/bin/lint --quiet --sdk-home $SDK --compile-sdk-version 35 \
        --libraries $SDK/platforms/android-35/android.jar \
        --check IssueA,IssueB --xml expected.xml .

    # from the crate root
    cargo build
    ./target/debug/lintel parity tests/fixtures/lint/<detector>/<case> --only IssueA,IssueB \
        --lint-report tests/fixtures/lint/<detector>/<case>/expected.xml --examples

`--check` runs only those issues (and turns on ones that are off by default). The table lists, per
issue, findings both made, those only lint made (`missed`), those only lintel made (`extra`), and
how many of the matches agree on column (`col ok`) and message (`msg ok`). The goal is all exact.

Write fixtures that exercise every branch of the detector that you ported: each condition that
reports, and next to it the nearest case that must not report. The detector's source comments and
its issue explanation give the cases. Keep each fixture small. Put a manifest with
`<uses-sdk android:minSdkVersion="…">` where the detector depends on the SDK level, and pass the
same to lintel with `--min-sdk N`.

lint's own findings about your fixture that are not the issues under test do not matter (`--check`
keeps them out).

For checks that ship in a library's AAR (Compose and other androidx lint checks), lint needs the
library's classes and its `lint.jar`: both are under `~/.gradle/caches/` (search for the
artifact's AAR transform directory; `lint.jar` sits beside `classes.jar`), passed with
`--libraries <classes.jar>` and `--lint-rule-jars <lint.jar>`. If you cannot get lint to run them
on a fixture, compare against the project oracle your brief names instead, and say so.

## What to hand back

The files you were assigned, the fixtures with their `expected.xml`, and for each issue: ported
or not (with the reason in `UNPORTED`), and the parity you measured. If the XML or Kotlin tree is
wrong for some input, or a helper is missing from the shared code, report it with the smallest
input that shows it; do not edit shared files.
