// reports composable getter that only calls read only composables

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

val value: Int
    @Composable
    get() = currentValue()
