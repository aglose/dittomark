// allows configured receiver calls through invoked anonymous function values (upstream runs this with a configured option; here with the defaults)
package c064

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = fun() {
            focusRequester.requestFocus()
        }
        callback()
    }
}
