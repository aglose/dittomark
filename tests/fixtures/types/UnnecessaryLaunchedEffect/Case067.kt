// allows configured receiver calls through local functions invoked from local lambda values (upstream runs this with a configured option; here with the defaults)
package c067

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun helper() {
            focusRequester.requestFocus()
        }
        val callback = {
            helper()
        }
        callback()
    }
}
