// reports configured receiver references wrapped in local function values (upstream runs this with a configured option; here with the defaults)
package c095

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun wrap(callback: () -> Unit): () -> Unit = {}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = wrap(focusRequester::requestFocus)
        callback()
    }
}
