// allows configured local helper references invoked through local aliases (upstream runs this with a configured option; here with the defaults)
package c090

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
        val callback = ::helper
        val alias = callback
        alias()
    }
}
