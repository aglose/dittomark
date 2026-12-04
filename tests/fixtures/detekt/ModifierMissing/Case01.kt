// errors when a Composable has a layout inside and it doesn't have a modifier

@Composable
fun Something1() {
    Row {
    }
}
@Composable
fun Something2() {
    Column(modifier = Modifier.fillMaxSize()) {
    }
}
@Composable
fun Something3(): Unit {
    SomethingElse {
        Box(modifier = Modifier.fillMaxSize()) {
        }
    }
}
@Composable
fun Something4(): Unit {
    SomethingElse {
        Box(modifier = Modifier.fillMaxSize()) {
        }
    }
}
@Composable
fun Something5(modifier: Modifier = Modifier) {
    Row {
        Text("Hi!")
    }
}
@Composable
fun Something6() {
    Column(modifier = BananaModifier.fillMaxSize()) {
    }
}
