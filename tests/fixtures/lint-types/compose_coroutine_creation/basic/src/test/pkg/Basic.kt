package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.launch

@Composable
fun Positives(flow: Flow<Int>) {
    val scope = rememberCoroutineScope()
    scope.launch { }
    scope.async { 1 }
    flow.launchIn(scope)
    GlobalScope.launch { }
    scope.launch(start = kotlinx.coroutines.CoroutineStart.LAZY) { }
    with(scope) {
        launch { }
        async { }
    }
    scope.run { launch { } }
    listOf(1, 2).forEach { scope.launch { } }
    if (true) {
        scope.async { }
    }
    scope?.launch { }
    scope.launch(block = { })
}

@Composable
fun Negatives(flow: Flow<Int>, onClick: () -> Unit) {
    val scope = rememberCoroutineScope()
    LaunchedEffect(Unit) {
        launch { }
        scope.launch { }
        flow.launchIn(this)
    }
    remember { scope.launch { } }
    val cb = { scope.launch { } }
    Clickable { scope.launch { } }
    scope.launch { launch { } ; async { } }
    Thread { scope.launch { } }
}

fun Clickable(onClick: () -> Unit) {}

fun NotComposable(scope: CoroutineScope, flow: Flow<Int>) {
    scope.launch { }
    scope.async { }
    flow.launchIn(scope)
}

class Holder(scope: CoroutineScope) {
    init { scope.launch { } }
    val job = scope.launch { }
}
