package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtClass

/** `@Suppress("OldClassNames")` still silences it: the rule's own alias. */
class DeprecatedAliasRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue("DeprecatedAlias", Severity.Maintainability, "Class names.", Debt.TEN_MINS)

    override val defaultRuleIdAliases: Set<String> = setOf("OldClassNames")

    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (klass.name?.endsWith("Impl") == true) {
            report(CodeSmell(issue, Entity.atName(klass), "${klass.name} is an implementation class."))
        }
    }
}
