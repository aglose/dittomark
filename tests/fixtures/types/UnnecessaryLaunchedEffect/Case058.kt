// allows configured receiver calls through local function references (upstream runs this with a configured option; here with the defaults)
package c058

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect("direct") {
        fun helper() {
            focusRequester.requestFocus()
        }
        (::helper)()
    }
    LaunchedEffect("stored") {
        fun helper() {
            focusRequester.requestFocus()
        }
        val callback = ::helper
        callback()
    }
    LaunchedEffect("invoke") {
        fun helper() {
            focusRequester.requestFocus()
        }
        val callback = ::helper
        callback.invoke()
    }
    LaunchedEffect("parenthesized") {
        fun helper() {
            focusRequester.requestFocus()
        }
        val callback = (::helper)
        callback()
    }
}
