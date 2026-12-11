package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtProperty

/** An empty message is reported as the issue's description. */
class EmptyMessageRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue("EmptyMessage", Severity.Warning, "Mutable top-level property.", Debt.FIVE_MINS)

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        if (property.isTopLevel && property.isVar) {
            report(CodeSmell(issue, Entity.from(property), ""))
        }
    }
}
