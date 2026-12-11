// allows configured local helper references assigned to local variables (upstream runs this with a configured option; here with the defaults)
package c083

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
        callback = ::helper
        callback()
    }
}
