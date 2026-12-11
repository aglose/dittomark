package rv

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.RuleSet
import io.gitlab.arturbosch.detekt.api.RuleSetProvider
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtClassOrObject
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtParameter
import org.jetbrains.kotlin.psi.KtProperty
import org.jetbrains.kotlin.psi.KtPropertyAccessor
import org.jetbrains.kotlin.psi.KtSecondaryConstructor
import org.jetbrains.kotlin.psi.psiUtil.containingClass
import org.jetbrains.kotlin.psi.psiUtil.containingClassOrObject
import org.jetbrains.kotlin.psi.psiUtil.isPrivate
import org.jetbrains.kotlin.psi.psiUtil.isPublic
import org.jetbrains.kotlin.psi.psiUtil.isProtected

class RvProvider : RuleSetProvider {
    override val ruleSetId: String = "RvV1"

    override fun instance(config: Config): RuleSet = RuleSet(ruleSetId, listOf(Vis(config)))
}

class Vis(config: Config) : Rule(config) {
    override val issue = Issue("Vis", Severity.Style, "v", Debt.FIVE_MINS)

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        report(CodeSmell(issue, Entity.atName(function), "fun ${function.name} pub=${function.isPublic} priv=${function.isPrivate()} prot=${function.isProtected()} local=${function.isLocal} top=${function.isTopLevel} cc=${function.containingClass()?.name} cco=${function.containingClassOrObject?.name} fq=${function.fqName?.asString()} abs=${function.hasModifier(org.jetbrains.kotlin.lexer.KtTokens.ABSTRACT_KEYWORD)} body=${function.hasBody()}"))
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        report(CodeSmell(issue, Entity.atName(property), "prop ${property.name} pub=${property.isPublic} local=${property.isLocal} top=${property.isTopLevel} member=${property.isMember} cc=${property.containingClass()?.name} fq=${property.fqName?.asString()}"))
    }

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        report(CodeSmell(issue, Entity.from(parameter), "param ${parameter.name} pub=${parameter.isPublic} priv=${parameter.isPrivate()} vv=${parameter.hasValOrVar()}"))
    }

    override fun visitPropertyAccessor(accessor: KtPropertyAccessor) {
        super.visitPropertyAccessor(accessor)
        report(CodeSmell(issue, Entity.from(accessor), "accessor get=${accessor.isGetter} pub=${accessor.isPublic}"))
    }

    override fun visitSecondaryConstructor(constructor: KtSecondaryConstructor) {
        super.visitSecondaryConstructor(constructor)
        report(CodeSmell(issue, Entity.from(constructor), "ctor pub=${constructor.isPublic}"))
    }

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        super.visitClassOrObject(classOrObject)
        report(CodeSmell(issue, Entity.atName(classOrObject), "cls ${classOrObject.name} pub=${classOrObject.isPublic} local=${classOrObject.isLocal} top=${classOrObject.isTopLevel()} fq=${classOrObject.fqName?.asString()}"))
    }
}
