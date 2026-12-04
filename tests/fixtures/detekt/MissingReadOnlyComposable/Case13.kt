// does not report composable function with read only usage and ordinary custom getter read

val LocalCount = compositionLocalOf { 0 }

val sideEffectingValue: Int
    get() = 1

@Composable
fun Example(): Int = LocalCount.current + sideEffectingValue
