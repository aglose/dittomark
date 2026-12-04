// does not report composition local current read with ordinary receiver call

fun localWithSideEffects(): CompositionLocal<Int> = compositionLocalOf { 0 }

@Composable
fun Example(): Int = localWithSideEffects().current
