// reports configured receiver references overwritten before local variable invocation (upstream runs this with a configured option; here with the defaults)
package c076

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = {}
        callback = focusRequester::requestFocus
        callback = {}
        callback()
    }
}
