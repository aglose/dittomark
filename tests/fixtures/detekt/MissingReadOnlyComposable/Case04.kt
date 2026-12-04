// reports composable function that reads chained read only composable property

val currentValue: Pair<Int, Int>
    @ReadOnlyComposable
    @Composable
    get() = 1 to 2

@Composable
fun Example(): Int = currentValue.first
