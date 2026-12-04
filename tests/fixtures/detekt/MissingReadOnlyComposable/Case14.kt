// does not report composable function with read only usage and delegated property read

val LocalCount = compositionLocalOf { 0 }

val token by lazy { 1 }

@Composable
fun Example(): Int = LocalCount.current + token
