// does not report composable function with read only usage and mutation

val LocalCount = compositionLocalOf { 0 }

var count = 0

@Composable
fun Example(): Int {
    count += 1
    return LocalCount.current
}
