package com.example.autocorrect

import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider

class AutoCorrectRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("AutoCorrectGuarded")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::RedundantToList,
            ::EmptyListOf,
        ),
    )
}
