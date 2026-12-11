// allows configured receiver calls through local lambda values invoked from local functions (upstream runs this with a configured option; here with the defaults)
package c066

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
        fun helper() {
            callback()
        }
        helper()
    }
}
