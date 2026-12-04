// reports composable function that only calls read only composables

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

@Composable
fun Example(): Int = currentValue()
