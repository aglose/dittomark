// reports composable function that reads read only composable property

val currentValue: Int
    @ReadOnlyComposable
    @Composable
    get() = 42

@Composable
fun Example(): Int = currentValue
