// passes when only one item emits up at the top level

@Composable
fun Something() {
    val something = rememberWhatever()
    Column {
        Text("Hi")
        Text("Hola")
    }
    LaunchedEffect(Unit) {
    }
}
