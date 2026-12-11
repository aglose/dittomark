// allows implicit suspend convention calls
package c045

import androidx.compose.runtime.*

class Result {
    suspend operator fun component1(): String = "value"
}

class Items {
    suspend operator fun iterator(): Iterator<Int> = listOf(1).iterator()
}

fun update(value: Any?) = Unit

@Composable
fun Example(result: Result, items: Items) {
    LaunchedEffect(Unit) {
        val (value) = result
        update(value)
    }
    LaunchedEffect(Unit) {
        for (item in items) {
            update(item)
        }
    }
}
