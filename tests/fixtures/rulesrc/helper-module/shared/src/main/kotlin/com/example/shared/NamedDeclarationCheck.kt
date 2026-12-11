package com.example.shared

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule

abstract class NamedDeclarationCheck(config: Config, description: String) : Rule(config, description) {
    protected fun startsWithAny(name: String, prefixes: List<String>): Boolean = prefixes.any { name.startsWith(it) && name.length > it.length }

    protected fun flag(entity: Entity, message: String) {
        report(Finding(entity, message))
    }
}
