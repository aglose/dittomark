// reports configured receiver references shadowed by local function values (upstream runs this with a configured option; here with the defaults)
package c097

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

inline fun immediately(block: () -> Unit) = block()

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        val callback = focusRequester::requestFocus
        immediately {
            val callback = {}
            callback()
        }
    }
}
