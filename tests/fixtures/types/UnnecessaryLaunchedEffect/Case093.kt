// allows configured receiver references created inside invoked local lambda values (upstream runs this with a configured option; here with the defaults)
package c093

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val outer = {
            val inner = focusRequester::requestFocus
            inner()
        }
        outer()
    }
}
