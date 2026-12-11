package fx.shared

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

class SharedProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("fxshared")
    override fun instance() = RuleSet(ruleSetId, listOf(::SharedRule))
}

class SharedRule(config: Config) : Rule(config, "fixture") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.from(klass), "x"))
    }
}
