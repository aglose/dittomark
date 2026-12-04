// does not report a wrapper around a value-returning composable

@Composable
fun ValueContent(): String = "value"

@Composable
fun Wrapper() = ValueContent()
