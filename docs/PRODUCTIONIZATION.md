# Productionization Plan: Portability, CI, and Local / Agent Usability

This plan turns `greenlight` from a working, high-fidelity analysis engine into a drop-in, portable CLI and CI gate that developers, CI pipelines, and coding agents (LLMs) can install in seconds and run reliably across Linux, macOS, and Windows.

---

## Current Baseline (as of `30b3f77f`)

What already works well:
- **Zero-dependency single Rust crate** (`edition = "2021"`), fast native binary with no JVM/daemon.
- **Measured runtime speed (Apple M4 Pro, 12 cores):**
  - HomeSafe (247k LOC): `312 ms` without model, `453 ms` with `.greenlight/model` (warm cache), `627 ms` with `--all-rules --ktlint` (717 rules).
  - Element X (501k LOC): `842 ms` with `.greenlight/model` (warm cache), `974 ms` with `--all-rules --ktlint`.
- **Fast repo CI & local pre-PR loop (`tools/ci/test.sh`):** `1m 58s` on GitHub Actions (down from `12m 57s`), `~41 s` clean / `~16–18 s` incremental locally.
- **Output formats:** `text`, `github` (auto-selected when `GITHUB_ACTIONS` is set), `json`, and `sarif`.
- **Library cache:** Persists decoded class/annotation answers in `GREENLIGHT_CACHE_DIR` / OS cache dir (`~/Library/Caches/greenlight`, `$XDG_CACHE_HOME/greenlight`, `%LOCALAPPDATA%\greenlight`).

Key gaps preventing frictionless adoption today:
1. **No published releases** (`git tag -l` is empty) and no local installer (`install.sh`, Homebrew, `cargo-binstall`, pre-commit).
2. **Linux binary portability risk:** `.github/workflows/release.yml` builds on `ubuntu-latest` (glibc 2.39), which fails on older Linux CI images (Ubuntu 22.04, Debian 12, Amazon Linux, Alpine).
3. **Missing release targets:** No `aarch64-unknown-linux-gnu` (ARM64 Linux CI / Graviton / Apple Silicon Docker) and no Windows release binary (`src/plugin.rs` stubs out non-Unix plugin loading).
4. **CI action gaps (`action.yml`):** No binary caching, no `GREENLIGHT_CACHE_DIR` caching, no Linux ARM64/Windows support, `token` is required even for public repos, no SARIF upload wiring, and no strict/fast type-model policy flags (`--no-types` / `--require-model`).
5. **CLI & agent UX gaps (`src/cli.rs`):** No `--version`/`-V`, no per-subcommand `--help` (except `model`), no positional file list or `--changed-since <ref>` diff mode, no `greenlight init` scaffolding, and single-threaded `greenlight fix`.

---

## Workstream 1: Cross-Platform Binary Portability & Releases

### 1.1 Fix Linux glibc compatibility & add musl variant
- **Problem:** Building on `ubuntu-latest` (Ubuntu 24.04) links dynamically against `GLIBC_2.39`. Downstream CI containers running Ubuntu 22.04, Debian Bookworm, Amazon Linux 2023, or Alpine fail at startup with `version 'GLIBC_2.39' not found`.
- **Changes (`.github/workflows/release.yml`):**
  - Build `x86_64-unknown-linux-gnu` on `ubuntu-22.04` (or inside a `quay.io/pypa/manylinux_2_28_x86_64` container for glibc 2.28 compatibility) while keeping dynamic glibc so `dlopen` plugins work.
  - Also publish a fully static `x86_64-unknown-linux-musl` tarball (and `aarch64-unknown-linux-musl`) for Alpine / distroless / scratch Docker images where dynamic plugins are not used.
  - Verify maximum glibc symbol version in the release job (`objdump -T greenlight | grep GLIBC_ | ...`) as a release gate.

### 1.2 Add Linux ARM64 and Windows targets
- **Linux ARM64 (`.github/workflows/release.yml`, `action.yml`):**
  - Add `aarch64-unknown-linux-gnu` on `ubuntu-24.04-arm` (or cross-compiled in `manylinux_2_28_aarch64`).
  - Handle `Linux-aarch64` in `action.yml`.
- **Windows (`src/plugin.rs`, `.github/workflows/release.yml`, `action.yml`, `tests/plugin.rs`):**
  - Replace the `#[cfg(not(unix))]` error stub in `src/plugin.rs` with zero-dependency `kernel32` FFI (`LoadLibraryW`, `GetProcAddress`, `GetLastError`), supporting `.dll` plugins.
  - Update `tests/plugin.rs` (`plugin_in`) to recognize `example_plugin*.dll` on Windows.
  - Add `x86_64-pc-windows-msvc` to `.github/workflows/release.yml` (packaging `.zip` alongside `.tar.gz`, or `.tar.gz` with `bsdtar` / `.zip` for Windows).
  - Add a Windows CI matrix job (or cross-compile check) to `.github/workflows/ci.yml` so Windows regressions are caught on PRs.

### 1.3 Release binary runtime optimization (PGO) & supply-chain hygiene
- **Profile-Guided Optimization (PGO) in `.github/workflows/release.yml`:**
  - Step 1: Build instrumented binary (`RUSTFLAGS="-Cprofile-generate=/tmp/pgo"`).
  - Step 2: Run the binary over the crate's own fixture corpus (`tests/fixtures/` — detekt, lint, ktlint, types) to gather representative lexer/parser/resolver branch profiles.
  - Step 3: Merge with `llvm-profdata merge` and rebuild with `RUSTFLAGS="-Cprofile-use=/tmp/pgo/merged.profdata -Cllvm-args=-pgo-warn-missing-function"`.
  - Expected impact: **10–20% faster runtime** across HomeSafe/Element X with zero source changes.
- **Supply-chain provenance:**
  - Add `actions/attest-build-provenance@v2` (SLSA provenance) alongside `checksums.txt` in `release.yml`.
  - Pin MSRV (`rust-version = "1.82"` or current tested floor) in `Cargo.toml` and verify in CI.

---

## Workstream 2: Local Installation & Distribution Channels

Make installing `greenlight` locally (and inside ephemeral agent sandboxes) a single command with no Rust toolchain required:

1. **Shell installer (`scripts/install.sh` / hosted at repo root or release asset):**
   - Detects OS (`Darwin`, `Linux`), arch (`x86_64`, `aarch64`/`arm64`), and musl vs glibc on Linux.
   - Downloads the release tarball + `checksums.txt` from GitHub Releases (supports `GREENLIGHT_VERSION`, `GREENLIGHT_INSTALL_DIR`, and `GH_TOKEN` for private repos).
   - Verifies SHA-256 checksum before extracting into `~/.local/bin` (or `/usr/local/bin`).
2. **Homebrew formula (tap repo `aglose/homebrew-tap` auto-updated by `release.yml`):**
   - Enables `brew install aglose/tap/greenlight` on macOS (Apple Silicon + Intel) and Linux.
3. **`cargo-binstall` metadata in `Cargo.toml`:**
   - Add `[package.metadata.binstall]` pointing `pkg-url` to the GitHub Release asset template so `cargo binstall greenlight` installs the prebuilt binary in ~2 seconds instead of compiling fat LTO for 3 minutes.
4. **Pre-commit integration (`.pre-commit-hooks.yaml`):**
   - Expose two hooks:
     - `greenlight-check`: runs `greenlight check` on staged Kotlin/XML/Gradle files.
     - `greenlight-fix`: runs `greenlight fix` on staged Kotlin files.

---

## Workstream 3: GitHub Action & CI Ergonomics (`action.yml`)

Upgrade `action.yml` from a minimal downloader into a fast, production-grade CI gate:

### 3.1 Built-in caching
- **Binary cache:** Cache `${RUNNER_TEMP}/greenlight-${version}` (or `actions/cache@v4` keyed on `greenlight-bin-${os}-${arch}-${version}`) to avoid repeated GitHub Release downloads and API rate limits.
- **Library type-index cache (`GREENLIGHT_CACHE_DIR`):**
  - Add inputs `cache: true` (default) and `cache-key-prefix`.
  - Point `GREENLIGHT_CACHE_DIR` at a known directory and wire `actions/cache@v4` keyed on `greenlight-libs-${os}-${version}-${hashFiles('**/*.gradle*', '**/libs.versions.toml', '.greenlight/model')}` with restore-keys fallback.
  - Eliminates the ~500–700 ms cold jar-inflation hit on repeat CI runs.

### 3.2 Action inputs, security, and Code Scanning
- **Optional `token`:** Change `required: true` → `required: false`, `default: ${{ github.token }}` so public repos need zero secret setup while private repos can still pass `secrets.GREENLIGHT_TOKEN`.
- **Flexible `version`:** Support `latest` (resolved via GitHub API) as well as pinned `vX.Y.Z` tags.
- **SARIF / Code Scanning:** Add optional `sarif-file` input (writes SARIF report via `--format sarif --output <file>`) so users can pass it straight to `github/codeql-action/upload-sarif@v3`, plus a `working-directory`-aware `github` annotation path prefix so monorepos annotate the right file paths.
- **Outputs:** Export `findings-count` and `binary-path` as step outputs so subsequent workflow steps can invoke `greenlight` directly (e.g., running `fix --dry-run` or `baseline` in the same job).

### 3.3 Explicit type-model policies for CI (`src/cli.rs`, `src/config.rs`, `src/engine.rs`)
Currently, if `.greenlight/model` is missing, `greenlight check` emits a warning and still runs pass 2 with 0 libraries (~150 ms spent resolving <20% of calls). Add explicit flags and `[types]` TOML options:
- **`--no-types` / `[types] enabled = false`:** Skip the second-pass type resolver completely. Useful for ultra-fast (~100–150 ms) syntactic PR gates when Gradle hasn't run `greenlight model`.
- **`--require-model` / `[types] require-model = true`:** Exit 2 with a clear error if `.greenlight/model` is missing or stale (instead of silently degrading to partial resolution). Ideal for strict CI gates where typed rules are required.
- **Portable `.greenlight/model` paths (investigation/enhancement):** `.greenlight/model` currently stores machine-specific absolute paths (`~/.gradle/caches/...`, `$ANDROID_HOME/...`). Supporting placeholder prefixes (`$GRADLE_USER_HOME`, `$ANDROID_HOME`, `$JAVA_HOME`) when writing/reading `.greenlight/model` allows caching `.greenlight/model` across CI runners whose home/SDK paths differ.

---

## Workstream 4: CLI Polish & Local / LLM Agent Workflow UX

Make `greenlight` effortless for both humans and coding agents running pre-PR checks:

### 4.1 Standard CLI conventions (`src/cli.rs`, `build.rs`)
- **`--version` / `-V` / `version`:** Print `greenlight <CARGO_PKG_VERSION> (<short-git-sha> <target>)` using a minimal zero-dep `build.rs` (falling back gracefully when `.git` is absent, e.g., source tarballs).
- **Per-subcommand `--help` / `-h`:** Handle `--help` / `-h` inside `parse_args` for `check`, `fix`, `baseline`, `rules`, `parity`, `dump`, `parse-check`, and `test-rules` instead of failing with `unknown option --help`.
- **Clean exit-code contract (documented in `USAGE` and `README.md`):**
  - `0`: clean (no new findings, or `--exit-zero` set).
  - `1`: findings reported (or `--dry-run` would modify files / `--strict` stale baseline entries).
  - `2`: usage, configuration, model, or I/O error.
- **`--exit-zero`:** Report findings without failing the process (useful for shadow-mode CI rollouts and agent diagnostic runs).

### 4.2 Targeted & diff-only checking (huge win for LLMs & pre-commit)
- **Positional file/directory paths:** Allow `greenlight check path/to/Foo.kt path/to/Bar.kt` (auto-detecting project root via nearest `greenlight.toml` / `settings.gradle.kts` / `.git`, while scoping reported findings to the specified paths).
- **`--changed-since <git-ref>` (e.g., `--changed-since origin/main` or `--changed-since HEAD`):**
  - Shells out to `git diff --name-only --diff-filter=ACMR <ref>` plus untracked files (optional `--staged` for pre-commit).
  - **Subtlety to get right:** Cross-file project rules and the type resolver need project declarations for accuracy, so `--changed-since` should filter *reported* findings (or restrict single-file pass-1 checks while still respecting project scope when typed/project rules are active). Document both modes clearly.
- **`--files-from <FILE|- >`:** Read newline-delimited file paths from a file or stdin (for `git diff ... | greenlight check --files-from -` and `lint-staged`).

### 4.3 `greenlight init` repo auto-scaffolding
- Add `greenlight init [ROOT]` that inspects an existing Kotlin/Android repository and writes a starter `greenlight.toml`:
  - Detects detekt YAML (`config/detekt/detekt.yml`, `detekt.yml`, `tools/detekt/*.yml`).
  - Detects `lint.xml` (`lint.xml`, `app/lint.xml`, `tools/lint/lint.xml`).
  - Detects `.editorconfig` (suggests `[ktlint] enabled = true` if present).
  - Detects `minSdk` from `build.gradle.kts` / `AndroidManifest.xml`.
  - Detects existing detekt/lint/ktlint baselines and prints the exact `greenlight baseline --import ...` migration command.
  - Never overwrites an existing `greenlight.toml` without `--force`.

### 4.4 Parallelize `greenlight fix` (`src/cli.rs`)
- Currently `cmd_fix` (`src/cli.rs:890`) formats files serially on the main thread.
- Fan out `fix_source` across `cfg.threads` via `std::thread::scope` (matching `Engine::run`), keeping deterministic sorted stdout reporting.
- Cuts full-repo formatting on Element X (4,462 files) from several seconds to sub-second.

### 4.5 Machine-readable JSON schema & LLM ergonomics
- Stabilize and version `--format json` output (or add `--format json-v1` / document exact fields: `rule`, `origin`, `file`, `line`, `col`, `severity`, `message`).
- Add `greenlight explain <RULE_ID>` (or `greenlight rules --json`): prints rule origin, rule set, default active status, supported options, and whether it requires types — lets LLMs inspect rule behavior without grepping source code.
- Respect `NO_COLOR` / `CLICOLOR_FORCE` if/when colored terminal output is added to `Format::Text` (keeping piped output plain by default).

---

## Workstream 5: Rust Crate & Custom-Rule Library Polish

For teams embedding `greenlight` as a Rust library (`cli::run_with`) or authoring plugins (`src/api/`):
1. **Enable & verify doc tests:** Currently `cargo test` reports `3 ignored` doc tests. Ensure public API examples in `src/api/`, `src/plugin.rs`, and `src/cli.rs` compile and pass as real doctests.
2. **Public API hygiene:** Audit `pub` exports in `src/lib.rs` so external rule crates (`examples/ported_greenlight.rs`, `examples/example_plugin.rs`) depend on a clean, documented surface rather than internal parser/engine types.
3. **Plugin ABI compatibility test:** Add an automated CI test verifying that a mismatched `ABI` version produces a clean error message and that `PluginExtV1` extension size negotiation works across versions.

---

## Phased PR Roadmap

Each phase is scoped to be independently reviewable, tested with `tools/ci/test.sh`, and immediately useful:

| Phase / PR | Scope | Key Files | Acceptance Criteria |
|---|---|---|---|
| **PR 1: CLI Polish & Agent Ergonomics** | `--version`/`-V` (with `build.rs` git SHA), per-subcommand `--help`, `--no-types`, `--require-model`, `--exit-zero`, parallel `greenlight fix`, `rules --json` | `build.rs`, `src/cli.rs`, `src/config.rs`, `src/engine.rs`, `tests/` | All subcommands handle `--help`; `--version` prints version + SHA; `--no-types` skips pass 2 (verified via `--stats`); `fix` runs in parallel; `tools/ci/test.sh` passes |
| **PR 2: Targeted & Diff Checking** | Positional file paths on `check`/`fix`, `--changed-since <ref>`, `--files-from`, `.pre-commit-hooks.yaml` | `src/cli.rs`, `src/config.rs`, `src/engine.rs`, `.pre-commit-hooks.yaml`, `tests/` | `greenlight check Foo.kt` and `--changed-since HEAD` work cleanly with zero false positives and millisecond latency; integration tests cover staged/unstaged/deleted files |
| **PR 3: Cross-Platform Portability & Releases** | Linux glibc 2.28/2.35 + musl builds, `aarch64-unknown-linux-gnu`, Windows `LoadLibraryW` in `src/plugin.rs` + Windows release target, PGO in `release.yml`, `install.sh`, `binstall` metadata | `.github/workflows/release.yml`, `.github/workflows/ci.yml`, `src/plugin.rs`, `tests/plugin.rs`, `Cargo.toml`, `scripts/install.sh` | All 5+ targets build cleanly; Linux gnu binary verified against glibc ≤ 2.35; Windows plugin test passes; PGO benchmark shows runtime gain |
| **PR 4: GitHub Action v1** | Binary + `GREENLIGHT_CACHE_DIR` caching, Linux ARM64 + Windows support, optional `token`, `version: latest`, `sarif-file` + outputs | `action.yml`, `README.md`, `docs/TRYING-IT-OUT.md` | Action tested end-to-end on Linux x64, Linux ARM64, and macOS; warm cache hits verified in workflow logs |
| **PR 5: Onboarding & `v0.1.0` Cut** | `greenlight init`, portable `$GRADLE_USER_HOME`/`$ANDROID_HOME`/`$JAVA_HOME` paths in `.greenlight/model`, doctests + `README.md` quickstart, tag `v0.1.0` | `src/cli.rs`, `src/model/`, `README.md`, `docs/TRYING-IT-OUT.md` | `greenlight init` produces a working `greenlight.toml` on HomeSafe and Element X; `v0.1.0` release published with checksums & provenance; HomeSafe consumes `aglose/greenlight@v0.1.0` |

---

## Verification Checklist Before Calling Production-Ready

- [x] `tools/ci/test.sh` passes on Linux (`x86_64`, `aarch64`), macOS (`arm64`), and Windows (`x86_64`).
  - CI runs it on `ubuntu-latest`, `ubuntu-24.04-arm` and `windows-latest`; macOS `arm64` (Apple M4 Pro) is run locally before each merge, as there is no macOS job.
- [x] Linux release binary runs inside a clean `ubuntu:22.04` and `debian:12` container (`ldd` / glibc check), and musl binary runs inside `alpine:latest`.
  - Checked by the release workflow on every tag (v0.1.0 through v0.1.3): gnu binaries built against glibc 2.28, run in `ubuntu:22.04` and `debian:12`; musl binaries in `alpine:latest`.
- [x] `scripts/install.sh` installs and runs `greenlight --version` in a fresh container with no Rust toolchain installed.
  - The release's `verify-install` job, after publishing (also the Homebrew cask from `aglose/homebrew-tap`, now `greenlight`).
- [ ] `greenlight check --changed-since origin/main` completes in `< 150 ms` on HomeSafe and `< 500 ms` on Element X for a 1–5 file edit.
  - Status (2026-12-07, release build at `d2f547e2`, median of 9 after a warm-up, Apple M4 Pro, 12 cores, under a load average of 5 from other apps; no `.dittomark/model`, each project with the `dittomark.toml` `init` wrote then): HomeSafe **met**, 95 ms for 1 file and 91 ms for 5 (full run 97 ms). Element X **not met**: 649 ms for 1 file and 653 ms for 5, more than its full run (526 ms).
  - Why: since #142 a targeted run analyses the whole project whenever a rule that looks across files is on (it reports only the targeted files' findings), so it costs a full run plus git; on Element X `git ls-files --others --exclude-standard` alone takes about 190 ms. Narrowing the second pass (#140) was reverted for correctness (order-dependent resolver caches). Next: a narrowed second pass that keeps the caches' order, and the untracked-file listing off the critical path (or `core.untrackedCache`).
- [x] `aglose/greenlight@v0.1.0` runs as a green PR check in HomeSafe with cached `GREENLIGHT_CACHE_DIR` and posts inline PR annotations.
  - HomeSafe runs `aglose/dittomark@v0.1.1` (codeAbode87/HomeSafe#387, merged, before the rename to greenlight in #153): green, the second run restores the binary and `DITTOMARK_CACHE_DIR` from cache, and findings appear as inline annotations. The action itself is tested end to end on Linux x64, Linux ARM64, macOS and Windows (`action-test.yml`).

## Sign-off (2026-12-08)

As of #145. Later work (#147–#153: the adoption-gap batches, the rename to greenlight, releases 0.1.2 and 0.1.3) is not covered here.

| PR | State |
|---|---|
| PR 1: CLI polish & agent ergonomics | Done (#129, #139) |
| PR 2: Targeted & diff checking | Done (#135, #140, #142); speed on Element X open (above) |
| PR 3: Portability & releases | Done (#132, #137): 7 archives, checksums, provenance attestations, glibc 2.28 + musl, Linux ARM64, Windows, `install.sh`, Homebrew cask |
| PR 4: GitHub Action v1 | Done (#130, #145): caching, `latest`, SARIF, outputs, Linux ARM64 + Windows |
| PR 5: Onboarding & `v0.1.0` | Done: `init` (#136, #145), `v0.1.0` through `v0.1.3` published, HomeSafe consumes the action |

`init` on the two projects (as of #145, before the rename to greenlight):

- **HomeSafe**: the file it writes gives 0 new findings against HomeSafe's baseline (3,464 entries; 4 stale ones for `greenlight baseline` to drop). It writes `type-resolution = "off"`, as HomeSafe's CI runs plain `detekt`.
- **Element X**: everything is in an included build of convention plugins, which `init` reads (#145): type resolution on (CI runs `detektFull`, which depends on the variants' detekt tasks), `buildUponDefaultConfig = true`, detekt applied to the modules' source sets, the convention's detekt and ktlint excludes, minSdk 24, and the build logic itself not checked. That took a first run from 5,495 new findings to 413 (63 errors). What remains is not `init`'s: Element X uses detekt 2.0.0-alpha.6, which it does not follow (`docs/KNOWN-GAPS.md`; its configuration keeps 15 rules in the rule sets alpha.6 had them in, so their settings are not read under alpha.7), and the model here was incomplete (most of its libraries were no longer on disk). Not compared with a fresh run of Element X's own Gradle tasks.

Open follow-ups:

- `--changed-since` on large projects (Element X above).
- Resolver slowness on pathological inputs (cyclic type ladders, deep nesting; present in 0.1.0 and 0.1.1).
- Four stale entries in HomeSafe's lint baseline.
- `init`'s reading of the build is heuristic. An aggregate task counts as typed through its own blocks, a helper that passes it what it is given, or a value it names. minSdk comes from build logic only when every line that sets it is read and agrees. An exclude is active only when it holds for every module the tool checks: no condition around it, every convention that applies the tool reaches it, and sources come from the source sets' directories. Otherwise it is written commented out. Settings made through third-party plugins are not seen. Its comments say what it inferred and from where, and every key can be edited. Every finding confirmed by five adversarial review rounds is fixed and tested.
- detekt 2.0.0-alpha.6 (Element X's release): not followed.
- `greenlight check --stats` reports 377 syntax errors in 10 of Element X's files; not yet looked into.
