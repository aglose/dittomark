package com.example.helperrules

import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider

class HelperRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("HelperRules")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::ShortNames,
            ::ForbiddenSuffix,
            ::PrefixedFunctions,
        ),
    )
}
