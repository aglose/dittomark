// allows configured receiver calls through invoked local lambda values (upstream runs this with a configured option; here with the defaults)
package c063

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = {
            focusRequester.requestFocus()
        }
        callback()
    }
}
