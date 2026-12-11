package diff2

import dev.detekt.api.Config
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtNamedFunction

class ExtReport(config: Config) : Rule(config, "Functions named bad.") {
    override fun visit(root: KtFile) {
        super.visit(root)
        root.declarations.filterIsInstance<KtNamedFunction>().filter { it.name == "bad" }.forEach { function ->
            report(function, "Function '${function.name.orEmpty()}' is a top-level declaration to remove.")
        }
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (function.name == "worse") report(function.nameIdentifier ?: function, "Function worse.")
    }
}
