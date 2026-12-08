package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.produceState
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*
import other.Scope
import other.LaunchHolder
import other.launch

@Composable
fun Wrap(content: @Composable () -> Unit) { content() }

@Composable
fun RecvWrap(content: @Composable CoroutineScope.() -> Unit) {}

fun plain(block: () -> Unit) {}

// 1: star imports, typealias receiver, generic receiver, nullable, !!, parens
@Composable
fun <T : CoroutineScope> Star(a: Scope, b: T, c: CoroutineScope?, d: StateFlow<Int>, e: MutableSharedFlow<String>) {
    a.launch { }
    b.async { 1 }
    c!!.launch { }
    (a).launch { }
    d.launchIn(a)
    e.onEach { }.launchIn(b)
    a.async<Int> { 2 }
    MainScope().launch(Dispatchers.Default) { }
    CoroutineScope(Dispatchers.Main).launch { }
    a.launch { }.cancel()
}

// 2: local function shadowing, local property invoke, member beats extension
@Composable
fun Shadow(scope: CoroutineScope) {
    fun launch(block: () -> Unit) {}
    launch { }
    with(scope) { launch { } }
    val async: (() -> Unit) -> Unit = { }
    async { }
    LaunchHolder().launch { }
    val launchIn = LaunchHolder()
    launchIn { }
}

class MyScope : CoroutineScope by MainScope() {
    fun launch(block: () -> Unit) {}
}

@Composable
fun MemberWins(s: MyScope) {
    s.launch { }
    with(s) { launch { } }
}

// 3: other packages, explicitly imported overload
@Composable
fun Other(scope: CoroutineScope) {
    scope.launch("tag") { }
    other.async { }
    scope.async { }
}

// 4: composable receivers / extensions / nested lambdas
@Composable
fun CoroutineScope.Ext() {
    launch { }
    this.async { }
}

@Composable
fun Nested(scope: CoroutineScope) {
    Wrap { scope.launch { } }
    plain { Wrap { scope.launch { } } }
    Wrap { plain { scope.launch { } } }
    RecvWrap { launch { } }
    DisposableEffect(Unit) { scope.launch { }; onDispose { } }
    produceState(0) { launch { }; value = 1 }
    val x = run { scope.launch { } }
    scope.let { it.launch { } }
    scope.apply { launch { } }.also { it.async { } }
    repeat(2) { scope.launch { } }
    scope.takeIf { true }?.launch { }
}

// 5: unresolved / wrong receiver types
@Composable
fun Broken(scope: CoroutineScope) {
    unknownScope.launch { }
    "s".launch { }
    missing().async { }
    scope.launch(unknownArg) { }
    scope.launch(1, 2, 3, 4) { }
}

// 6: backticks, comments, newlines, labels, callable references
@Composable
fun Spacing(scope: CoroutineScope, flow: Flow<Int>) {
    scope.`launch` { }
    scope
        .launch { }
    scope. /* c */ async { }
    flow
        .launchIn(scope)
    val r = scope::launch
    l@{ scope.launch { } }
    val k = (CoroutineScope::launch)
}

// 7: suppression forms
@Composable
@Suppress("CoroutineCreationDuringComposition")
fun Sup1(scope: CoroutineScope) { scope.launch { } }

@Suppress("all")
@Composable
fun Sup2(scope: CoroutineScope) { scope.launch { } }

@Composable
fun Sup3(scope: CoroutineScope) {
    @Suppress("CoroutineCreationDuringComposition") scope.launch { }
}
