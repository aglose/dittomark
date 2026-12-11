package com.example.autocorrect

import dev.detekt.api.Config
import dev.detekt.api.Rule
import dev.detekt.api.modifiedText
import org.jetbrains.kotlin.psi.KtFile

/**
 * A rule that fixes what it reports when `autoCorrect` is on, in the shape of Faire's
 * `AutoCorrectRule` (faire-detekt-rules): each fix waits in `pending` (the text to replace and its
 * replacement) and is applied to the file's text after the walk, through `modifiedText`. With
 * `autoCorrect` off nothing is pending and the file is left alone.
 */
abstract class AutoCorrectRule(config: Config, description: String) : Rule(config, description) {

    protected val pending = mutableListOf<Pair<String, String>>()

    override fun preVisit(root: KtFile) {
        pending.clear()
    }

    override fun postVisit(root: KtFile) {
        if (pending.isEmpty()) return
        var text = root.modifiedText ?: root.text
        for ((original, replacement) in pending) {
            text = text.replaceFirst(original, replacement)
        }
        root.modifiedText = text
    }
}
