// allows configured receiver references invoked through local functions called after assignment (upstream runs this with a configured option; here with the defaults)
package c079

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = {}
        fun invoke() {
            callback()
        }
        callback = focusRequester::requestFocus
        invoke()
    }
}
