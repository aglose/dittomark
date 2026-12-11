package com.example.helperrules

import com.example.shared.SuffixMatcher
import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtClassOrObject

/** A helper class, constructed in the rule, and its members. */
class ForbiddenSuffix(config: Config) : Rule(config, "Class names must not end in a generic suffix.") {
    private val matcher = SuffixMatcher(listOf("Impl", "Util", "Helper"))

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        super.visitClassOrObject(classOrObject)
        val name = classOrObject.name ?: return
        val hit = matcher.find(name) ?: return
        report(Finding(Entity.atName(classOrObject), "$name ends in the generic suffix $hit (${matcher.size} are forbidden)."))
    }
}
