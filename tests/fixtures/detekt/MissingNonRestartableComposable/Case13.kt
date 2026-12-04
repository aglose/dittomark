// does not report a Unit wrapper that ignores a composable result

@Composable
fun ValueContent(): String = "value"

@Composable
fun Wrapper() {
    ValueContent()
}
