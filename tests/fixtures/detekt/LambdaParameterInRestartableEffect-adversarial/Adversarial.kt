package adv

@Composable
fun KeyInOtherEffect(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
    DisposableEffect(onClick) { onDispose {} }
}

@Composable
fun NamedKey(onClick: () -> Unit) {
    LaunchedEffect(key1 = onClick) { onClick() }
}

@Composable
fun ParenthesizedKey(onClick: () -> Unit) {
    LaunchedEffect((onClick)) { onClick() }
}

@Composable
fun DotSelectorForward(onClick: () -> Unit) {
    LaunchedEffect(Unit) { x.foo(onClick) }
}

@Composable
fun SafeSelectorForward(onClick: () -> Unit) {
    LaunchedEffect(Unit) { x?.foo(onClick) }
}

@Composable
fun SafeInvoke(onClick: (() -> Unit)?) {
    LaunchedEffect(Unit) { onClick?.invoke() }
}

@Composable
fun DotInvoke(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick.invoke() }
}

@Composable
fun NestedLaunch(onClick: () -> Unit) {
    LaunchedEffect(Unit) { scope.launch { onClick() } }
}

@Composable
fun IfForwardElse(onClick: () -> Unit, onOther: () -> Unit) {
    LaunchedEffect(Unit) { foo(if (x) null else onOther) }
}

@Composable
fun IfForwardBoth(onClick: () -> Unit, onOther: () -> Unit) {
    LaunchedEffect(Unit) { foo(if (x) onClick else onOther) }
}

@Composable
fun IfForwardBlock(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(if (x) { onClick } else null) }
}

@Composable
fun WhenForward(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(when { else -> onClick }) }
}

@Composable
fun LabeledLambda(onClick: () -> Unit) {
    LaunchedEffect(Unit) label@{ onClick() }
}

@Composable
fun AnnotatedLambda(onClick: () -> Unit) {
    LaunchedEffect(Unit) @Foo { onClick() }
}

@Composable
fun TwoTrailing(onClick: () -> Unit, onOther: () -> Unit) {
    LaunchedEffect(Unit, { onOther() }) { onClick() }
}

@Composable
fun FunctionArgument(onClick: () -> Unit) {
    LaunchedEffect(Unit, block = { onClick() })
}

@Composable
fun DisposableForward(onClick: () -> Unit) {
    DisposableEffect(Unit) {
        onDispose(onClick)
    }
}

@Composable
fun DisposableInside(onClick: () -> Unit) {
    DisposableEffect(Unit) {
        onDispose { onClick() }
    }
}

@Composable
fun ParamNamedOnDispose(onDispose: () -> Unit) {
    DisposableEffect(Unit) {
        onDispose()
    }
}

@Composable
fun LifecycleStart(onStopOrDispose: () -> Unit, onStart: () -> Unit) {
    LifecycleStartEffect(Unit) {
        onStart()
        onStopOrDispose()
    }
}

@Composable
fun LifecycleEvent(onStopOrDispose: () -> Unit) {
    LifecycleEventEffect(Unit) {
        onStopOrDispose()
    }
}

@Composable
fun ShadowedAfter(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
    val onClick = {}
}

@Composable
fun ShadowedBefore(onClick: () -> Unit) {
    val onClick by rememberUpdatedState(onClick)
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun ShadowedInOneEffectOnly(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
    run {
        val onClick = {}
        LaunchedEffect(Unit) { }
    }
}

@Composable
fun EffectInNestedFunction(onClick: () -> Unit) {
    fun nested() {
        LaunchedEffect(Unit) { onClick() }
    }
}

@Composable
fun EffectInDefault(onClick: () -> Unit, x: Int = LaunchedEffect(Unit) { onClick() }) {
}

@Composable
fun BacktickedParam(`onClick`: () -> Unit) {
    LaunchedEffect(Unit) { `onClick`() }
}

@Composable
fun DuplicateParam(onClick: () -> Unit, onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun AliasParam(onClick: MyLambda, other: Alias, third: FunI) {
    LaunchedEffect(Unit) { onClick(); other(); third() }
}

typealias Alias = () -> Unit

fun interface FunI {
    fun run()
}

@Composable
fun QualifiedEffect(onClick: () -> Unit) {
    androidx.compose.runtime.LaunchedEffect(Unit) { onClick() }
}

@Composable
fun ProduceRetained(onClick: () -> Unit) {
    val x = produceRetainedState(0) { onClick() }
}

@Composable
fun KeyedEffectUse(onClick: () -> Unit) {
    KeyedEffect(Unit) { onClick() }
}

class Ctor @Composable constructor(onClick: () -> Unit, x: Unit = LaunchedEffect(Unit) { onClick() }) {
    @Composable
    constructor(onTap: () -> Unit) : this(onTap, Unit) {
        LaunchedEffect(Unit) { onTap() }
    }
}

val anon = @Composable fun(onClick: () -> Unit) {
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun KeyAsCall(onClick: () -> Unit) {
    LaunchedEffect(onClick()) { onClick() }
}

@Composable
fun ArrayKey(onClick: () -> Unit) {
    LaunchedEffect(arrayOf(onClick)) { onClick() }
}

@Composable
fun ForwardCall(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(onClick()) }
}

@Composable
fun SpreadForward(onClick: () -> Unit) {
    LaunchedEffect(Unit) { foo(*onClick) }
}

@Composable
fun ShadowDestructuring(onClick: () -> Unit) {
    val (onClick, b) = pair
    LaunchedEffect(Unit) { onClick() }
}

@Composable
fun ShadowInLambdaParam(onClick: () -> Unit) {
    LaunchedEffect(Unit) { items.forEach { onClick -> onClick() } }
}
