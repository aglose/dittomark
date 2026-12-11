// allows configured receiver references invoked through local aliases (upstream runs this with a configured option; here with the defaults)
package c072

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = focusRequester::requestFocus
        val alias = callback
        alias()
    }
}
