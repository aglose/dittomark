// does not report a wrapper with a dynamic default expression

fun defaultValue(): String = "value"

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String = defaultValue()) = Content(value)
