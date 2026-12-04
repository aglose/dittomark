package a

typealias Callback = () -> Unit
fun interface Listener { fun on() }

@Composable
fun Invoked(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun Keyed(onClick: () -> Unit) {
    LaunchedEffect(onClick) { onClick() }
}

@Composable
fun KeyedInOtherEffect(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
    DisposableEffect(onClick) { onDispose {} }
}

@Composable
fun Forwarded(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(onClick) }
}

@Composable
fun ForwardedNamed(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(callback = onClick) }
}

@Composable
fun ForwardedIf(onA: () -> Unit, onB: () -> Unit) {
    LaunchedEffect(Unit) { foo(if (x) onA else onB) }
}

@Composable
fun ForwardedElse(onA: () -> Unit, onB: () -> Unit) {
    LaunchedEffect(Unit) { foo(if (x) other else onB) }
}

@Composable
fun DotSelector(onClick: () -> Unit) {
    LaunchedEffect(Unit) { x.onClick() }
}

@Composable
fun DotSelectorForwarding(onClick: () -> Unit) {
    LaunchedEffect(Unit) { x.foo(onClick) }
}

@Composable
fun SafeSelector(onClick: () -> Unit) {
    LaunchedEffect(Unit) { x?.onClick() }
}

@Composable
fun Disposable(onDispose: () -> Unit, onStart: () -> Unit) {
    DisposableEffect(Unit) {
        onStart()
        onDispose { }
    }
}

@Composable
fun Lifecycle(onStopOrDispose: () -> Unit, onResume: () -> Unit) {
    LifecycleResumeEffect(Unit) {
        onResume()
        onStopOrDispose { }
    }
}

@Composable
fun LifecycleStart(onPauseOrDispose: () -> Unit) {
    LifecycleStartEffect(Unit) {
        onPauseOrDispose { }
    }
}

@Composable
fun Alias(onA: Callback, onB: Listener) {
    LaunchedEffect(Unit) { onA(); onB() }
}

@Composable
fun Nullable(onA: (() -> Unit)?) {
    LaunchedEffect(Unit) { onA?.invoke(); foo(onA) }
}

@Composable
fun Shadowed(onClick: () -> Unit) {
    val onClick by rememberUpdatedState(onClick)
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun ShadowedAfter(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
    val onClick = 1
}

@Composable
fun NestedEffect(onClick: () -> Unit) {
    Column {
        val onClick = remember { onClick }
        LaunchedEffect(Unit) { onClick() }
    }
}

@Composable
fun LabeledLambda(onClick: () -> Unit) {
    LaunchedEffect(Unit) lbl@{ onClick() }
}

@Composable
fun ArgumentLambdaOnly(onClick: () -> Unit) {
    LaunchedEffect(Unit, block = { onClick() })
}

@Composable
fun TwoTrailing(onA: () -> Unit, onB: () -> Unit) {
    produceState(0) { onA() }
    KeyedEffect(1) { onB() }
    produceRetainedState(0) { onA() }
    LifecycleEventEffect(Lifecycle.Event.ON_START) { onB() }
}

@Composable
fun NotLambda(onClick: String) {
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun InsideLambda(onClick: () -> Unit) {
    LaunchedEffect(Unit) { items.forEach { onClick() } }
}

@Composable
fun Qualified(onClick: () -> Unit) {
    androidx.compose.runtime.LaunchedEffect(Unit) { onClick() }
}

fun NotComposable(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
}
