// allows configured local helpers inside lambdas assigned to local variables (upstream runs this with a configured option; here with the defaults)
package c089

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
        callback = { helper() }
        callback()
    }
}
