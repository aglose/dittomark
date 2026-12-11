// reports configured receiver references invoked through overwritten local aliases (upstream runs this with a configured option; here with the defaults)
package c081

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback: () -> Unit = focusRequester::requestFocus
        var alias: () -> Unit = callback
        alias = {}
        alias()
    }
}
