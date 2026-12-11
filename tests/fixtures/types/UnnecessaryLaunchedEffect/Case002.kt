// allows direct nested and operator suspend calls
package c002

import androidx.compose.runtime.*

suspend fun fetch() = Unit
operator suspend fun Int.get(index: Int): Int = index

class Action {
    suspend operator fun invoke() = Unit
}

data class Number(val value: Int) {
    suspend operator fun plus(other: Number) = Number(value + other.value)
}

@Composable
fun Example() {
    LaunchedEffect("direct") {
        fetch()
    }
    LaunchedEffect("nested") {
        repeat(2) { fetch() }
    }
    LaunchedEffect("array") {
        1[0]
    }
    LaunchedEffect("invoke") {
        Action()()
    }
    LaunchedEffect("binary") {
        Number(1) + Number(2)
    }
}
