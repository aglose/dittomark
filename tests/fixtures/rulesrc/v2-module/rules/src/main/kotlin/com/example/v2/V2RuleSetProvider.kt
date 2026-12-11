package com.example.v2

import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider

class V2RuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("V2Rules")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::TooManyFunctions,
            ::PrunedWalk,
            ::OffsetReport,
            ::OptionReader,
            ::SignatureVariety,
        ),
    )
}
