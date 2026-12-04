// fails when a composable uses nested functions to emit multiple pieces of content

@Composable
fun Something() {
    @Composable
    fun Potato() {
        Text("1")
    }
    Potato()
    Potato()
}
