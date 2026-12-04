// reports read only usage inside labeled eager stdlib lambda

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

@Composable
fun Example(): Int = run label@{
    currentValue()
}
