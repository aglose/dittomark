package a

@Composable
fun Reported(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Text("a")
}

@Composable
fun Nullable(modifier: Modifier = Modifier, onClick: (() -> Unit)?) {
    Text("a")
}

@Composable
fun HasDefault(modifier: Modifier = Modifier, onClick: () -> Unit = {}) {
    Text("a")
}

@Composable
fun ComposableType(modifier: Modifier = Modifier, onClick: @Composable () -> Unit) {
    Text("a")
}

@Composable
fun NotOn(modifier: Modifier = Modifier, click: () -> Unit) {
    Text("a")
}

@Composable
fun NoModifier(onClick: () -> Unit) {
    Text("a")
}

@Composable
fun CustomModifier(modifier: MyModifier, onClick: () -> Unit) {
    Text("a")
}

@Composable
fun NoEmission(modifier: Modifier = Modifier, onClick: () -> Unit) {
    remember { 1 }
}

@Composable
fun DenylistedOnly(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Box { Text("inside a denylisted call") }
}

@Composable
fun EmitsViaModifierArg(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Custom(modifier = modifier)
}

@Composable
fun EmitsInDefault(modifier: Modifier = Modifier, onDone: () -> Unit, x: Int = Text("a")) {
}

@Composable
fun AliasType(modifier: Modifier = Modifier, onClick: Action) {
    Text("a")
}

@Composable
fun EmitsInDefaultLast(modifier: Modifier = Modifier, onClick: () -> Unit = { Text("a") }) {
}
