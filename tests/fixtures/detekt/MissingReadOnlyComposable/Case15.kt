// does not report composable function with read only usage and custom operator call

val LocalCounter = compositionLocalOf { Counter(0) }

class Counter(val value: Int) {
    operator fun plus(other: Counter): Counter = Counter(value + other.value)
}

@Composable
fun Example(other: Counter): Counter = LocalCounter.current + other
