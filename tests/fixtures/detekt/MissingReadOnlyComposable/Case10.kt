// does not report composable function that calls non read only composable

@Composable
fun EmitsContent() {
}

@Composable
fun Example() {
    EmitsContent()
}
