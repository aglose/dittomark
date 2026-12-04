// does not report composable function that reads chained non read only composable property

val currentValue: Pair<Int, Int>
    @Composable
    get() = 1 to 2

@Composable
fun Example(): Int = currentValue.first
