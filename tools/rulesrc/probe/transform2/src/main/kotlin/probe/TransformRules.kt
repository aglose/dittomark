package probe

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import dev.detekt.api.config
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtProperty

class TransformProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("ProbeTransformSet")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::ProbeOptionsTransform))
}

/**
 * `by config(default) { transform }` and `by config(default, String::toRegex)`: the transform
 * runs on the default and on the configured value, once per rule instance (a rule instance is
 * made per file).
 */
class ProbeOptionsTransform(config: Config) : Rule(config, "Probe config with a transform") {
    private val allowed: Regex by config("^(is|has)", String::toRegex)
    private val names: List<String> by config("a,b") { it.split(",") }
    private val unique: Set<String> by config("x,y,x") { it.split(",").toSet() }
    private val count: Int by config("3") { it.toInt() }
    private val upper: String by config("up") { it.uppercase() }

    override fun visitKtFile(file: KtFile) {
        if (file.name == "Options.kt") {
            report(
                Finding(
                    Entity.from(file),
                    "allowed=$allowed names=${names.joinToString("|")} unique=${unique.joinToString("|")} " +
                        "count=${count + 1} upper=$upper",
                ),
            )
        }
        super.visitKtFile(file)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        val name = property.name ?: return
        report(Finding(Entity.atName(property), "$name matches=${allowed.containsMatchIn(name)} listed=${name in names} inSet=${name in unique}"))
    }
}
