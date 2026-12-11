package rv

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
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
    override val ruleSetId = RuleSetId("Rv")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::Vis))
}

class Vis(config: Config) : Rule(config, "v") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        report(Finding(Entity.atName(function), "fun ${function.name} pub=${function.isPublic} priv=${function.isPrivate()} prot=${function.isProtected()} local=${function.isLocal} top=${function.isTopLevel} cc=${function.containingClass()?.name} cco=${function.containingClassOrObject?.name} fq=${function.fqName?.asString()} abs=${function.hasModifier(org.jetbrains.kotlin.lexer.KtTokens.ABSTRACT_KEYWORD)} body=${function.hasBody()}"))
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        report(Finding(Entity.atName(property), "prop ${property.name} pub=${property.isPublic} local=${property.isLocal} top=${property.isTopLevel} member=${property.isMember} cc=${property.containingClass()?.name} fq=${property.fqName?.asString()}"))
    }

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        report(Finding(Entity.from(parameter), "param ${parameter.name} pub=${parameter.isPublic} priv=${parameter.isPrivate()} vv=${parameter.hasValOrVar()}"))
    }

    override fun visitPropertyAccessor(accessor: KtPropertyAccessor) {
        super.visitPropertyAccessor(accessor)
        report(Finding(Entity.from(accessor), "accessor get=${accessor.isGetter} pub=${accessor.isPublic}"))
    }

    override fun visitSecondaryConstructor(constructor: KtSecondaryConstructor) {
        super.visitSecondaryConstructor(constructor)
        report(Finding(Entity.from(constructor), "ctor pub=${constructor.isPublic}"))
    }

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        super.visitClassOrObject(classOrObject)
        report(Finding(Entity.atName(classOrObject), "cls ${classOrObject.name} pub=${classOrObject.isPublic} local=${classOrObject.isLocal} top=${classOrObject.isTopLevel()} fq=${classOrObject.fqName?.asString()}"))
    }
}
