@Composable
fun currentValue(): Int = 42

val value: Int
    @ReadOnlyComposable
    @Composable
    get() = currentValue()
