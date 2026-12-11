package com.example.v2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.config
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtNamedFunction

/**
 * Counts the functions of a file in preVisit / visitNamedFunction / postVisit and reports at the
 * file's package (or first declaration). A fresh instance per file: the count starts at zero.
 */
class TooManyFunctions(config: Config) : Rule(config, "Too many functions in one file.") {
    private val limit: Int by config(2)
    private var count = 0
    private var firstName: String? = null

    override fun preVisit(root: KtFile) {
        count = 0
        firstName = null
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (firstName == null) {
            firstName = function.name
        }
        count++
    }

    override fun postVisit(root: KtFile) {
        if (count > limit) {
            report(Finding(Entity.atPackageOrFirstDecl(root), "$count functions (limit $limit), the first is $firstName."))
        }
    }
}
