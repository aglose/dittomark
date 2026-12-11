// reports configured receiver references wrapped in immediately invoked calls (upstream runs this with a configured option; here with the defaults)
package c096

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun wrap(callback: () -> Unit): () -> Unit = {}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        wrap(focusRequester::requestFocus)()
    }
}
