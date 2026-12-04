// reports a wrapper with compiler-static defaults

object Defaults

@Composable
fun Content(value: String, defaults: Defaults) {}

@Composable
fun Wrapper(value: String = "value", defaults: Defaults = Defaults) =
    Content(value, defaults)
