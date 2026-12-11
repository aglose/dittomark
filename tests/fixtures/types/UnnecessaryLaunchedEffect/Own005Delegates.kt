// Own cases: locals delegated to a State or a Lazy, as composables keep callbacks and flags.
package own005

import androidx.compose.runtime.*

fun update(value: Any?) = Unit

@Composable
fun Delegates(onDone: () -> Unit, onSuspend: suspend () -> Unit, onValue: (Int) -> Unit, flag: Boolean) {
    val latestOnDone by rememberUpdatedState(onDone)
    LaunchedEffect("delegatedcallback") { latestOnDone() }
    val latestSuspend by rememberUpdatedState(onSuspend)
    LaunchedEffect("delegatedsuspend") { latestSuspend() }
    val latestOnValue by rememberUpdatedState(onValue)
    LaunchedEffect("delegatedvalue") { latestOnValue(1) }
    val isOn by rememberUpdatedState(flag)
    LaunchedEffect("delegatedflag") {
        if (!isOn) {
            latestOnDone()
        }
    }
    var count by remember { mutableStateOf(0) }
    LaunchedEffect("delegatedcount") { update(count + 1) }
    LaunchedEffect("delegatedassign") { count = 2 }
    LaunchedEffect("delegatedcompare") { update(count > 1) }
    val lazyCb by lazy { { update(1) } }
    LaunchedEffect("lazycallback") { lazyCb() }
}

class UiState(
    val eventSink: (Int) -> Unit,
    val suspendSink: suspend (Int) -> Unit,
    val nullableSink: ((Int) -> Unit)?,
)

@Composable
fun Sinks(state: UiState, other: UiState?) {
    LaunchedEffect("sink") { state.eventSink(1) }
    LaunchedEffect("suspendsink") { state.suspendSink(1) }
    LaunchedEffect("safesink") { other?.eventSink(1) }
    LaunchedEffect("nullablesink") { state.nullableSink?.invoke(1) }
    LaunchedEffect("withsink") { with(state) { eventSink(2) } }
}
