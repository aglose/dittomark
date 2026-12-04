// no errors when a Composable has valid parameters

@Composable
fun Something(a: String, b: (Int) -> Unit) {}
@Composable
fun Something(a: State<String>) {}
