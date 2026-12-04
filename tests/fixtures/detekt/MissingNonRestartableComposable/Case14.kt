// reports a composable property getter that only forwards to one child

@Composable
fun Content() {}

val Wrapper: Unit
    @Composable
    get() = Content()
