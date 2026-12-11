// reports configured receiver references assigned after local variable invocation (upstream runs this with a configured option; here with the defaults)
package c075

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = {}
        callback()
        callback = focusRequester::requestFocus
    }
}
