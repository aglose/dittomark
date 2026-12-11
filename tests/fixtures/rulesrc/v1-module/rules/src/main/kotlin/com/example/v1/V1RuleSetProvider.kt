package com.example.v1

import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.RuleSet
import io.gitlab.arturbosch.detekt.api.RuleSetProvider

class V1RuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = "V1Rules"

    override fun instance(config: Config): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            GlobalScopeUsageRule(config),
            BannedWordsRule(config),
            DeprecatedAliasRule(config),
            EmptyMessageRule(config),
            ConditionRule(config),
            OptionsRule(config),
        ),
    )
}
