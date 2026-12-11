package diff2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass
import org.jetbrains.kotlin.psi.KtFile

class BomPackageProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Diff2")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::BomPackage))
}

// What the file's package is, and where its first declaration starts, when the file starts with a
// byte order mark: the compiler detekt runs on is given the text as it is.
class BomPackage(config: Config) : Rule(config, "Package of a file with a byte order mark.") {
    override fun visit(root: KtFile) {
        super.visit(root)
        report(Finding(Entity.atPackageOrFirstDecl(root), "package '${root.packageFqName}' of '${root.name}' (${root.text.length} chars)"))
    }

    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.from(klass), "class '${klass.name}' at ${klass.textRange.startOffset} in '${klass.containingKtFile.packageFqName}'"))
    }
}
