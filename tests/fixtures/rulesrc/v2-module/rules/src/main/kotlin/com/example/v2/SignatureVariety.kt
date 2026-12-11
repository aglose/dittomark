package com.example.v2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtClass
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtObjectDeclaration
import org.jetbrains.kotlin.psi.KtProperty

/**
 * One finding per kind of entity, so a baseline holds one signature of each kind: a class, an
 * object, a function with parameters, a property (with a leading comment), a name identifier.
 */
class SignatureVariety(config: Config) : Rule(config, "Entity kinds.") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (klass.name?.startsWith("Sig") == true) {
            report(Finding(Entity.from(klass), "class ${klass.name}"))
            klass.nameIdentifier?.let { report(Finding(Entity.from(it), "class name ${klass.name}")) }
        }
    }

    override fun visitObjectDeclaration(declaration: KtObjectDeclaration) {
        super.visitObjectDeclaration(declaration)
        if (declaration.isCompanion()) {
            report(Finding(Entity.atName(declaration), "companion of ${declaration.parent.parent.javaClass.simpleName}"))
        }
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (function.valueParameters.size >= 2) {
            report(Finding(Entity.from(function), "fun ${function.name} takes ${function.valueParameters.size}"))
        }
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        if (property.isMember && property.name?.startsWith("sig") == true) {
            report(Finding(Entity.from(property), "property ${property.name}"))
        }
    }
}
