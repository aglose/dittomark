package diff2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtObjectDeclaration
import org.jetbrains.kotlin.psi.KtProperty

class NullLetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Diff2")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::NullLet, ::OrEmptyName))
}

// The scope functions are extensions of `T`, nullable included: they run on a null receiver.
class NullLet(config: Config) : Rule(config, "Scope functions on a nullable value.") {
    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        val text = property.typeReference?.text
        val untyped = text.let { it == null }
        val viaRun = text.run { this == null }
        val viaTake = text.takeIf { it != null } ?: "none"
        val viaUnless = text.takeUnless { it == null } ?: "none"
        val viaAlso = text.also { it?.length } ?: "none"
        val viaApply = text.apply { this?.length } ?: "none"
        report(
            Finding(
                Entity.from(property),
                "${property.name}: untyped=$untyped run=$viaRun take=$viaTake unless=$viaUnless also=$viaAlso apply=$viaApply",
            ),
        )
    }
}

// `name` of a declaration is a `String?`: an anonymous function or object has none.
class OrEmptyName(config: Config) : Rule(config, "The name of a declaration, or nothing.") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        report(Finding(Entity.from(function), "function '${function.name.orEmpty()}'"))
    }

    override fun visitObjectDeclaration(declaration: KtObjectDeclaration) {
        super.visitObjectDeclaration(declaration)
        val name = declaration.name.orEmpty()
        report(Finding(Entity.from(declaration), "object '$name' has ${name.length} characters"))
    }
}
