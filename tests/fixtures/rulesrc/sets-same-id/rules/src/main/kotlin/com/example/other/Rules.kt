package com.example.other

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

class OtherProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Other")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::Foo))
}

/** A rule `Foo` in two rule sets: two rules. */
class Foo(config: Config) : Rule(config, "Reports classes.") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.atName(klass), "other ${klass.name}"))
    }
}
