// reports initialized configured receiver references overwritten before local variable invocation (upstream runs this with a configured option; here with the defaults)
package c082

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback = focusRequester::requestFocus
        callback = {}
        callback()
    }
}
