// does not report read only usage inside deferred lambda

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

@Composable
fun Example(): () -> Int = {
    currentValue()
}
