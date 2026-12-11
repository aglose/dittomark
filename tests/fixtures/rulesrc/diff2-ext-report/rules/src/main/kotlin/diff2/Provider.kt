package diff2

import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider

class Diff2Provider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Diff2")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::ExtReport,
        ),
    )
}
