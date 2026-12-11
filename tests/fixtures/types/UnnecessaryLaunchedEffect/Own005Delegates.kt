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
