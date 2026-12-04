// passes when it's a valid composable but has a local composable function

@Composable
fun Something() {
    @Composable
    fun Potato() {
        Text("1")
    }
    Potato()
}
