// passes out when modifier is used in too deep in the hierarchy but has a non-emitter parent

@Composable
fun Something(modifier: Modifier = Modifier) {
    Dialog {
        Text("Hi", modifier = modifier)
    }
}
@Composable
fun Something(modifier: Modifier = Modifier) {
    Apple {
        Text("Hi", modifier = modifier)
    }
}
