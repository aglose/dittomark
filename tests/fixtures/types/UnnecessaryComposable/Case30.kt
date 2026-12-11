package c30

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalText = compositionLocalOf { "text" }

@Composable
fun BuildStringExample(): String = buildString {
    append(LocalText.current)
}

@Composable
fun BuildListExample(): List<String> = buildList {
    add(LocalText.current)
}

@Composable
fun BuildSetExample(): Set<String> = buildSet {
    add(LocalText.current)
}

@Composable
fun BuildMapExample(): Map<String, String> = buildMap {
    put(LocalText.current, LocalText.current)
}
