// does not report a wrapper that calculates an argument

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String) = Content(value.uppercase())
