// errors when a Composable without modifiers has a Composable inside with a modifier

@Composable
fun Something1() {
    Whatever(modifier = Modifier.fillMaxSize()) {
    }
}
@Composable
fun Something2(): Unit {
    SomethingElse {
        Whatever(modifier = Modifier.fillMaxSize()) {
        }
    }
}
