# Origin

Copied unmodified from <https://github.com/aws/aws-toolkit-jetbrains>, commit
`ee0978c0365be8e02678f718a3da0d6a5e0183ad`, branch `main`: the rule module `detekt-rules/` without its
tests (`detekt-rules/tst/`) and its `detekt.yml`.

Licence: Apache License 2.0, in `LICENSE` beside this file (the repository's own). Each source file
carries its copyright line and `SPDX-License-Identifier: Apache-2.0`. Copyright Amazon.com, Inc. or
its affiliates.

Used by `tests/rule_sources.rs` as an input to `greenlight rules --sources`: a detekt 2.x module whose
provider keys the rules by `RuleName(…)`, passes one rule an argument besides `config`, and has a
rule that needs type resolution (`RequiresAnalysisApi`).
