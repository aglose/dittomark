// reports a composable that only forwards to one composable child

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String) = Content(value)
