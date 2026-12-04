// reports composable function that only reads composition local current

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(): Int = LocalCount.current
