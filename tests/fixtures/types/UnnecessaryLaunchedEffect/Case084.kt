// reports configured local helper references assigned after local variable invocation (upstream runs this with a configured option; here with the defaults)
package c084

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
        var callback: () -> Unit = {}
        callback()
        callback = ::helper
    }
}
