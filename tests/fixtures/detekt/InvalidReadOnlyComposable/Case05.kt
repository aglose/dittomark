val currentValue: Int
    @ReadOnlyComposable
    @Composable
    get() = 42

@ReadOnlyComposable
@Composable
fun Example(): Int = currentValue
