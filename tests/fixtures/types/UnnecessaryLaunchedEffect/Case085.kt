// allows configured local helper references invoked before later reassignment (upstream runs this with a configured option; here with the defaults)
package c085

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun first() {
            focusRequester.requestFocus()
        }
        fun second() = Unit
        var callback = ::first
        callback()
        callback = ::second
    }
}
