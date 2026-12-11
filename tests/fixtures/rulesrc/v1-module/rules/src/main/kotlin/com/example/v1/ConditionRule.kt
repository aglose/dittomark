package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtNamedFunction

/** Only files in the `app` package are visited: `visitCondition` is `super && ...`. */
class ConditionRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue("Condition", Severity.Style, "Functions in app files.", Debt.FIVE_MINS)

    override fun visitCondition(root: KtFile): Boolean =
        super.visitCondition(root) && root.packageFqName.asString() == "app"

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        report(CodeSmell(issue, Entity.atName(function), "Function ${function.name} is in an app file."))
    }
}
