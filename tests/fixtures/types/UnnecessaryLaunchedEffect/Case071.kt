// allows configured receiver references stored and passed to inline calls (upstream runs this with a configured option; here with the defaults)
package c071

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

inline fun immediately(block: () -> Unit) = block()

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = focusRequester::requestFocus
        immediately(callback)
    }
}
