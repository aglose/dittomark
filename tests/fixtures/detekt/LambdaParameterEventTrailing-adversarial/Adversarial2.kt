package adv2

@Composable
fun Suppressed(modifier: Modifier = Modifier, @Suppress("LambdaParameterEventTrailing") onClick: () -> Unit) {
    Text("a")
}

@Composable
fun AnnotatedLambdaParam(modifier: Modifier = Modifier, @Foo onClick: () -> Unit) {
    Text("a")
}

@Composable
fun OnlyParam(onClick: () -> Unit) {
    Text("a")
}

@Composable
fun ModifierAfter(onClick: () -> Unit, modifier: Modifier = Modifier) {
    Text("a")
}

@Composable
fun ModifierWithoutDefault(modifier: Modifier, onClick: () -> Unit) {
    Text("a")
}
