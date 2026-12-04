// does not report composable getter that calls non read only composable

@Composable
fun EmitsContent() {
}

val value: Unit
    @Composable
    get() = EmitsContent()
