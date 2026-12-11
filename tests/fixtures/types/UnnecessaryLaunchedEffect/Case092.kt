// reports shadowed configured local helper references (upstream runs this with a configured option; here with the defaults)
package c092

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

inline fun immediately(block: () -> Unit) = block()

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun helper() {
            focusRequester.requestFocus()
        }
        val callback = ::helper
        immediately {
            val callback = {}
            callback()
        }
    }
}
