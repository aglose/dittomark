// greenlight VERSION lint hand-off: `greenlight rules --lint-handoff --format gradle-kts`.
//
// Disables the lint issues greenlight checks itself under this configuration (2 ids), so lint runs
// only the others, as the project's lint.xml and lint { } decide. Sets abortOnError = false:
// greenlight gates the report. A lint baseline the build sets stays in effect (AGP cannot unset
// it): take it over with `greenlight baseline --import lint-baseline.xml` and remove it from the
// build.
//
//   ./gradlew lintDebug
//
// Each Android module writes build/reports/lint-results-debug.xml (a com.android.lint module
// build/reports/lint-results.xml), with absolute paths. Read them back in the same job:
//
//   greenlight check . --imported-only --require-imports --import-lint '**/build/reports/lint-results-debug.xml'
//
// or name each one in greenlight.toml:
//
//   [import]
//   lint = ["app/build/reports/lint-results-debug.xml"]
//   required = true
//
// The ids are lint 9.6's. A lint that does not know one reports UnknownIssueId (a warning) at the
// module's build file.
//
// Note: --keep: DefaultLocale stay with lint.
//
// In each Android module's build.gradle.kts (a com.android.lint module: the lint { } block alone).
// A module that gets its lint options from a convention plugin needs them there instead.
android {
    lint {
        disable += listOf(
            "CommitPrefEdits",
            "HardcodedText",
        )
        abortOnError = false
    }
}
