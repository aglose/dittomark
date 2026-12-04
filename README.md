# dittomark

detekt's rules, Android lint's checks and compose-rules as one fast check, with one baseline.

dittomark is a single Rust crate with no dependencies: its own Kotlin lexer and parser (a flat tree
shaped like the Kotlin compiler's PSI), its own XML parser, and every rule running in one pass over
each file on every core. There is no daemon, no cache and no build step: a whole Android project is
checked in tens of milliseconds, cold.

Fidelity is the point. A dittomark rule reports exactly what the original rule of the same id
reports: the same file, line, column and message. Each port is checked against the original tool's
own output, on real projects and on fixtures made from the original's tests (`tests/fixtures/`,
each with the real tool's `expected.xml`).

Checks that need the compiler (resolved types, the classpath) are not guessed at. They keep running
in the original tools, where they can afford to (nightly, on the main branch), and dittomark imports
their reports, so every finding meets one baseline and one gate.

> Status: in development. See `dittomark rules` for what is implemented, `scripts/verify.sh` for how
> fidelity is measured, and [docs/TRYING-IT-OUT.md](docs/TRYING-IT-OUT.md) for running it on another
> repository.

## Use

```bash
cargo build --release
./target/release/dittomark check PROJECT_DIR                 # findings not in the baseline; exit 1 if any
./target/release/dittomark baseline PROJECT_DIR --baseline dittomark-baseline.txt
./target/release/dittomark rules                             # every rule, and whether it is implemented
```

Configuration lives in `dittomark.toml` at the project root:

```toml
include = ["*/src/**/*.kt", "**/res/**/*.xml", "**/AndroidManifest.xml"]
exclude = ["**/build/**"]
baseline = "dittomark-baseline.txt"
rules = ["dittomark/rules.yml"]          # custom rule packs

[detekt]
config = "config/detekt/detekt.yml"   # the project's existing detekt configuration, read as is
# config = ["../detekt.yml", "detekt.yml"]   # or several, merged in order: later files win
build-upon-default-config = true
# version = "2.0.0-alpha.5"           # the project's detekt 2.0 release, if before alpha.7 (alpha.4 to .7)

[lint]
config = "lint.xml"                   # the project's existing lint.xml
min-sdk = 24

[import]                              # findings of the real tools, for checks that need types
lint = ["build/reports/lint-results-debug.xml"]
```

On GitHub Actions, findings are reported as annotations on the pull request's diff.

## Docs

- [docs/CUSTOM-RULES.md](docs/CUSTOM-RULES.md): your own rules (YAML rule packs, Rust rule crates, plugins), and keeping detekt and lint jars
- [docs/PORTING.md](docs/PORTING.md): the Kotlin tree, and porting a detekt rule
- [docs/PORTING-LINT.md](docs/PORTING-LINT.md): porting an Android lint detector
- [docs/TRYING-IT-OUT.md](docs/TRYING-IT-OUT.md): checklist for trying dittomark on another repository
