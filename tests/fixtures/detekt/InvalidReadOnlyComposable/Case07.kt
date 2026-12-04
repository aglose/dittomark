@ReadOnlyComposable
@Composable
fun localContext(): String = "context"

@ReadOnlyComposable
@Composable
fun Example(): String = localContext()
