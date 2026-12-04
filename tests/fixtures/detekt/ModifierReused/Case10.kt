// passes when modifier is an argument to an uppercase-rooted unrelated dot then call

@Composable
fun Something(modifier: Modifier) {
    Column(modifier = modifier) {
        Child(model = SomePipeline.then(modifier))
    }
}
