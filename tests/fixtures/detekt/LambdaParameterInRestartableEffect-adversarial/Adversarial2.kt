package adv2

@Composable
fun Suppressed(@Suppress("LambdaParameterInRestartableEffect") onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun NestedEffect(onClick: () -> Unit) {
    LaunchedEffect(Unit) {
        LaunchedEffect(onClick) { }
        onClick()
    }
}

@Composable
fun EffectInLambdaInsideEffect(onClick: () -> Unit, onOther: () -> Unit) {
    LaunchedEffect(Unit) {
        DisposableEffect(Unit) { onDispose { onOther() } }
    }
}

@Composable
fun KeyedByShadow(onClick: () -> Unit) {
    run {
        val onClick = {}
        LaunchedEffect(onClick) { onClick() }
    }
}
