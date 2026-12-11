// reports configured local helper calls inside overwritten initializer lambdas (upstream runs this with a configured option; here with the defaults)
package c087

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
        var callback = { helper() }
        callback = {}
        callback()
    }
}
