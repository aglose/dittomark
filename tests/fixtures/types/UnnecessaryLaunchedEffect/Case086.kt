// reports initialized configured receiver lambdas overwritten before local variable invocation (upstream runs this with a configured option; here with the defaults)
package c086

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback = { focusRequester.requestFocus() }
        callback = {}
        callback()
    }
}
