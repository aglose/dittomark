package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtNameReferenceExpression

/** The rule's id is its class name without the `Rule` suffix: read from `issue`, never inferred. */
class GlobalScopeUsageRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue(
        id = "GlobalScopeUsage",
        severity = Severity.Defect,
        description = "GlobalScope is used.",
        debt = Debt.TWENTY_MINS,
    )

    override fun visitReferenceExpression(expression: org.jetbrains.kotlin.psi.KtReferenceExpression) {
        super.visitReferenceExpression(expression)
        if (expression is KtNameReferenceExpression && expression.getReferencedName() == "GlobalScope") {
            report(CodeSmell(issue, Entity.from(expression), "Do not use GlobalScope."))
        }
    }
}
