package c8

import androidx.compose.runtime.Composable

@Composable
fun BuildStringExample(): String = buildString {
    var first = true
    append(first)
}

@Composable
fun BuildListExample(): List<String> = buildList {
    var item = "value"
    add(item)
}

@Composable
fun BuildSetExample(): Set<String> = buildSet {
    var item = "value"
    add(item)
}

@Composable
fun BuildMapExample(): Map<String, String> = buildMap {
    var key = "key"
    put(key, "value")
}
