// public and internal visibility Composables are checked for 'public_and_internal' configuration

@Composable
fun Something() {
    Row {
    }
}
@Composable
protected fun Something() {
    Column(modifier = Modifier.fillMaxSize()) {
    }
}
@Composable
internal fun Something() {
    SomethingElse {
        Box(modifier = Modifier.fillMaxSize()) {
        }
    }
}
@Composable
private fun Something() {
    Whatever(modifier = Modifier.fillMaxSize()) {
    }
}
