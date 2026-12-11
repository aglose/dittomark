# Origin

Copied unmodified from <https://github.com/detekt/detekt-custom-rule-template>, commit
`d2f693709f2d8d808c37576983f0b7760ccebebd`, branch `main`: `src/main/` (without the tests).

Licence: Apache License 2.0, in `LICENSE` beside this file (the repository's own).

Used by `tests/rule_sources.rs` as an input to `greenlight rules --sources`: detekt's own template
for a 1.x rule module, with a `config/config.yml` that turns its rule on.

Added for `tests/rulesrc.rs` (the template itself is unmodified): `check/src/Inner.kt` (the code the rule
checks, in package `check.src` so that detekt's InvalidPackageDeclaration is quiet), `check/detekt.yml`,
`case.txt`, `greenlight.toml`, and the goldens `expected.xml` and `baseline.xml`, which the real detekt
1.23.8 wrote through `tools/rulesrc/oracle.sh` (`tests/fixtures/rulesrc/regen.sh`).
