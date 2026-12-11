// allows configured receiver calls inside lambdas assigned to local variables (upstream runs this with a configured option; here with the defaults)
package c074

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = {}
        callback = { focusRequester.requestFocus() }
        callback()
    }
}
