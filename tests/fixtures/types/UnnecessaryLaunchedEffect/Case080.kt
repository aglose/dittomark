// reports configured receiver references invoked through local functions called before assignment (upstream runs this with a configured option; here with the defaults)
package c080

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
        invoke()
        callback = focusRequester::requestFocus
    }
}
