// reports single-call block bodies and parenthesized calls

@Composable
fun Content(value: String) {}

@Composable
fun BlockWrapper(value: String) {
    Content(value)
}

@Composable
fun ParenthesizedWrapper(value: String) = (((Content(value))))
