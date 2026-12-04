val currentValue: Pair<Int, Int>
    @Composable
    get() = 1 to 2

@ReadOnlyComposable
@Composable
fun Example(): Int = currentValue.first
