fun currentValue(): Int = 42

@ReadOnlyComposable
@Composable
fun Example(): Int = currentValue()
