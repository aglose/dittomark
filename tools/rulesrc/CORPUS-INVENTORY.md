# Inventory of the custom-rule corpus (WP03)

`greenlight rules --sources --json` over the corpus of the plan's survey: 46 public repositories,
309 concrete rule classes (`~/scratch/detekt-custom-corpus`, `SURVEY.md`; not in this repository).
Each repository was run with `--rule-sources` set to the module paths its `SOURCE.txt` lists, with
no `greenlight.toml` and no detekt configuration. Run on 2026-12-10.

Which of these rules are admitted or refused, and why (with this branch's table and with the
language-only view): `CORPUS-PARTITION.md` (gate G2, WP08).

## Result

| | Survey | Inventory |
|---|---|---|
| rule classes / registered rules | 309 | 325 registered + 1 registered by no provider |
| provider classes | 60 | 61 rule sets |
| detekt 1.x / 2.x rules | 161 / 148 | 161 / 147 registered (+1 unregistered 2.x) |
| 1.x id from `javaClass.simpleName` / `::class` | 65 | 65 (`issue-class-name`) |
| 1.x id a string (literal or constant) | 96 (20 + 71 + 5) | 96 (`issue-literal`) |
| 1.x literal = class name / minus `Rule` / unrelated | 20 / 71 / 5 | 20 / 72 / 4 |
| 2.x id: class name / `ruleName` / provider map key | most / 2 / (11 providers) | 118 / 2 / 27 |
| ids not read | | 0 |
| provider with no services file entry and no `@AutoService` | 1 sparse checkout | 1 (airbnb/viaduct) |
| provider listed only in the other generation's services file | | 1 (aws/aws-toolkit-jetbrains: a 2.x provider in `io.gitlab.arturbosch.detekt.api.RuleSetProvider`, which alpha.7 does not load, `PROBE-FINDINGS.md` section 10) |
| needs type resolution | 65 (25 `@RequiresTypeResolution`, 39 `RequiresAnalysisApi`, 1 `bindingContext` only) | 64 blocked (24, 39, 1) |

The differences, each accounted for:

- **appKODE/detekt-rules-compose, +17.** The survey counts only `detekt2/` (and `shared/`); the
  inventory reads all three paths of `SOURCE.txt`, so it also finds the same 17 rules in `detekt1/`
  (1.x API) and a 61st provider. `shared/` has no provider: it is reported as helper code, not as a
  problem.
- **Faire/faire-detekt-rules, -1.** `WithReceiverShouldHaveMultipleActions` is a concrete rule
  class that `FaireRuleSetProvider` does not register; detekt never runs it. The survey counts rule
  classes, the inventory registered rules (the class is listed as "registered by no provider").
- **1.x literals, 72 / 4 against 71 / 5.** The same 96 ids are read as literals; one of them is
  classed differently. All 72 of the inventory's "class name minus `Rule`" ids appear as that
  literal in the rule's file. The survey's per-rule tables are gone (its scripts were in a
  temporary directory), so the one rule cannot be named.
- **Type resolution, 64 against 65.** Outside appKODE's `detekt1/`, the corpus has 24
  `@RequiresTypeResolution` annotations (`grep`), and every class carrying one is blocked. The
  survey's 25th is not a marker the source shows; a rule typed only through what its code calls
  is the v0.3.0 loader's to refuse, not the inventory's.
- **proto-at-block/bitkey** read nothing on the first run: its package is `build.wallet…`, and
  discovery skipped every directory named `build`. Fixed: only a `build` directory beside a build
  script or `src/` is skipped (`src/rulesrc/index.rs`, `build_output_is_skipped_and_a_package_called_build_is_not`).

## Per repository

| Repository | API | Survey | Registered | Not registered | Rule sets | Ids not read |
|---|---|---|---|---|---|---|
| AChep/keyguard-app | 2.x | 5 | 5 | 0 | 1 | 0 |
| airbnb/viaduct | 1.x | 4 | 4 | 0 | 1 | 0 |
| airwallex/airwallex-payment-android | 1.x | 1 | 1 | 0 | 1 | 0 |
| anthropics/anthropic-sdk-java | 1.x | 20 | 20 | 0 | 1 | 0 |
| appKODE/detekt-rules-compose | 1.x/2.x | 17 | 34 | 0 | 2 | 0 |
| aws/aws-toolkit-jetbrains | 2.x | 4 | 4 | 0 | 1 | 0 |
| bitwarden/android | 1.x | 1 | 1 | 0 | 1 | 0 |
| cashapp/misk | 2.x | 1 | 1 | 0 | 1 | 0 |
| Certora/CertoraProver | 1.x | 7 | 7 | 0 | 1 | 0 |
| corda/corda | 1.x | 1 | 1 | 0 | 1 | 0 |
| DataDog/dd-sdk-android | 2.x | 11 | 11 | 0 | 2 | 0 |
| DavidVentura/offline-translator | 1.x | 1 | 1 | 0 | 1 | 0 |
| detekt/detekt-custom-rule-template | 1.x | 1 | 1 | 0 | 1 | 0 |
| divkit/divkit | 1.x/2.x | 2 | 2 | 0 | 2 | 0 |
| element-hq/element-x-android | 2.x | 2 | 2 | 0 | 1 | 0 |
| Faire/faire-detekt-rules | 2.x | 37 | 36 | 1 | 1 | 0 |
| garfiec/Librechat-Mobile | 1.x | 4 | 4 | 0 | 1 | 0 |
| getknit/knit | 2.x | 2 | 2 | 0 | 1 | 0 |
| greenart7c3/Amber | 2.x | 1 | 1 | 0 | 1 | 0 |
| hbmartin/hbmartin-detekt-rules | 1.x | 15 | 15 | 0 | 1 | 0 |
| inovait/kotlinova | 2.x | 1 | 1 | 0 | 1 | 0 |
| Ivy-Apps/detekt-explicit | 1.x | 5 | 5 | 0 | 1 | 0 |
| jonapoul/aktual | 2.x | 5 | 5 | 0 | 1 | 0 |
| kakao/prevue | 2.x | 12 | 12 | 0 | 2 | 0 |
| livekit/client-sdk-android | 1.x | 1 | 1 | 0 | 1 | 0 |
| mapbox/mapbox-search-android | 1.x | 1 | 1 | 0 | 1 | 0 |
| MartinStyk/apk-analyzer | 2.x | 20 | 20 | 0 | 1 | 0 |
| MateriiApps/Gloom | 1.x | 1 | 1 | 0 | 1 | 0 |
| mozilla-firefox/firefox | 1.x | 13 | 13 | 0 | 3 | 0 |
| oss-review-toolkit/ort | 2.x | 4 | 4 | 0 | 1 | 0 |
| PrimalHQ/primal-android-app | 1.x | 2 | 2 | 0 | 1 | 0 |
| proto-at-block/bitkey | 2.x | 6 | 6 | 0 | 1 | 0 |
| ProtonMail/android-mail | 1.x | 1 | 1 | 0 | 1 | 0 |
| ProtonVPN/android-app | 1.x | 1 | 1 | 0 | 1 | 0 |
| RBusarow/Dispatch | 1.x | 2 | 2 | 0 | 1 | 0 |
| RevenueCat/purchases-android | 1.x | 3 | 3 | 0 | 1 | 0 |
| santimattius/structured-coroutines | 1.x | 41 | 41 | 0 | 1 | 0 |
| SkyHanniStudios/SkyHanni | 2.x | 19 | 19 | 0 | 7 | 0 |
| tangem/tangem-app-android | 1.x | 1 | 1 | 0 | 1 | 0 |
| torlando-tech/columba | 1.x | 12 | 12 | 0 | 1 | 0 |
| typesafegithub/github-workflows-kt | 1.x | 1 | 1 | 0 | 1 | 0 |
| UnitTestBot/usvm | 1.x | 2 | 2 | 0 | 1 | 0 |
| VKCOM/vkid-android-sdk | 1.x | 3 | 3 | 0 | 1 | 0 |
| VKCOM/vkompose | 1.x | 2 | 2 | 0 | 1 | 0 |
| woocommerce/woocommerce-android | 1.x | 11 | 11 | 0 | 4 | 0 |
| xebia-functional/xef | 1.x | 2 | 2 | 0 | 1 | 0 |
