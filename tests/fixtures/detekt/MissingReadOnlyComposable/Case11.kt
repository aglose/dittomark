// does not report composable function that calls composable lambda parameter

@Composable
fun Example(content: @Composable () -> Unit) {
    content()
}
