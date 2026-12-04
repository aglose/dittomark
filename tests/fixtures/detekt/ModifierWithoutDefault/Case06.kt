// passes when a Composable has modifiers with defaults

@Composable
fun Something(modifier: Modifier = Modifier) {
    Row(modifier = modifier) {
    }
}
@Composable
fun Something(modifier: Modifier = Modifier.fillMaxSize()) {
    Row(modifier = modifier) {
    }
}
@Composable
fun Something(modifier: Modifier = SomeOtherValueFromSomeConstant) {
    Row(modifier = modifier) {
    }
}
