package probe

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.RequiresAnalysisApi
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.analysis.api.analyze
import org.jetbrains.kotlin.psi.KtDeclarationWithReturnType
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtProperty

class StateProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("ProbeTypedState")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::ProbeFirstBoolean,
            ::ProbeAllBoolean,
            ::ProbeNoBoolean,
        ),
    )
}

/**
 * Typed rules that carry state from one visit to the next: a type greenlight cannot tell on one
 * node changes what later visits and the file hook do, so greenlight must not withhold that node
 * alone (`typed-state-src/`, inferred types from JDK calls greenlight cannot type with no
 * classpath). Greenlight runs these too: no `try`, no `runCatching`.
 */

/** A `var` written after the type question: only the first Boolean property of a file. */
class ProbeFirstBoolean(config: Config) : Rule(config, "Probe a flag set after a type question"),
    RequiresAnalysisApi {

    private var done = false

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        if (!done && analyze(property) { (property as KtDeclarationWithReturnType).returnType.isBooleanType }) {
            done = true
            report(Finding(Entity.atName(property), "first boolean: ${property.name}"))
        }
    }
}

/** A counter the file hook reads: a file all of whose properties are Boolean. */
class ProbeAllBoolean(config: Config) : Rule(config, "Probe a counter read after the walk"),
    RequiresAnalysisApi {

    private var count = 0

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        if (analyze(property) { !(property as KtDeclarationWithReturnType).returnType.isBooleanType }) {
            count++
        }
    }

    override fun visitKtFile(file: KtFile) {
        super.visitKtFile(file)
        if (count == 0) {
            report(Finding(Entity.from(file), "all booleans"))
        }
    }
}

/** A flag the file hook reads: a file with no Boolean property. */
class ProbeNoBoolean(config: Config) : Rule(config, "Probe a flag read after the walk"),
    RequiresAnalysisApi {

    private var sawBoolean = false

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        if (analyze(property) { (property as KtDeclarationWithReturnType).returnType.isBooleanType }) {
            sawBoolean = true
        }
    }

    override fun visitKtFile(file: KtFile) {
        super.visitKtFile(file)
        if (!sawBoolean) {
            report(Finding(Entity.from(file), "no Boolean property"))
        }
    }
}
