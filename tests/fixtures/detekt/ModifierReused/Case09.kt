// passes when modifier is used as an argument to a non-modifier factory function

@Composable
fun Something(modifier: Modifier) {
    Column(modifier = modifier) {
        Icon(painter = PainterFactory.create(modifier))
    }
}
