package c15

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCounter = compositionLocalOf { Counter(0) }

class Counter(val value: Int) {
    operator fun plus(other: Counter): Counter = Counter(value + other.value)
}

@Composable
fun Example(other: Counter): Counter = LocalCounter.current + other
