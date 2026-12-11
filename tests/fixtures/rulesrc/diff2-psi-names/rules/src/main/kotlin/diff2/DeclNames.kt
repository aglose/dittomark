package diff2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtObjectDeclaration

class DeclNamesProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Diff2")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::DeclNames))
}

// `name` of the declarations the compiler names itself: an unnamed companion object is `Companion`
// in a class body and has no name at the top level; a script's is made from its file's name.
class DeclNames(config: Config) : Rule(config, "Declaration names.") {
    override fun visit(root: KtFile) {
        super.visit(root)
        root.declarations.forEach { report(Finding(Entity.from(it), "top level '${it.name.orEmpty()}' is ${it.name}")) }
    }

    override fun visitObjectDeclaration(declaration: KtObjectDeclaration) {
        super.visitObjectDeclaration(declaration)
        report(Finding(Entity.from(declaration), "object '${declaration.name}' companion=${declaration.isCompanion()}"))
    }
}
