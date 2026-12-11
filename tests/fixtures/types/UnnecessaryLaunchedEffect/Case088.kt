// reports configured receiver callback aliases created before assignment (upstream runs this with a configured option; here with the defaults)
package c088

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = {}
        val alias = callback
        callback = focusRequester::requestFocus
        alias()
    }
}
