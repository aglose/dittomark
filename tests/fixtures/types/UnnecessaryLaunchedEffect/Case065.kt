// allows configured receiver calls through immediately invoked lambda literals (upstream runs this with a configured option; here with the defaults)
package c065

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        ({
            focusRequester.requestFocus()
        })()
    }
}
