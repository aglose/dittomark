package com.example.v2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.config
import org.jetbrains.kotlin.psi.KtFile

/** Reports once per file with every option it reads, in the three ways a rule can read one. */
class OptionReader(config: Config) : Rule(config, "Options.") {
    private val label: String by config("from-code")
    private val names: List<String> by config(listOf("a", "b"))
    private val flag: Boolean by config(false)
    private val size: Int by config(7)

    override fun visitKtFile(file: KtFile) {
        super.visitKtFile(file)
        val shown = names.joinToString("|")
        report(Finding(Entity.from(file), "label=$label names=$shown flag=$flag size=$size file=${file.name}"))
    }
}
