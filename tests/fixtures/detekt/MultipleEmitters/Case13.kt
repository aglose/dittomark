// passes for early returns

@Composable
fun Something() {
    if (x) {
        Text("1")
        return
    }
    Text("2")
}
