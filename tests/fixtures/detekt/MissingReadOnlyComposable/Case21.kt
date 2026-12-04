// reports read only usage inside eager stdlib lambda

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

@Composable
fun Example(): Int = run {
    currentValue()
}
