// does not report composable function with read only usage and ordinary call

val LocalCount = compositionLocalOf { 0 }

fun trackMetric() {
}

@Composable
fun Example(): Int {
    trackMetric()
    return LocalCount.current
}
