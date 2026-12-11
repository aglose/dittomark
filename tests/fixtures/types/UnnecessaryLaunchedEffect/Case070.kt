// allows configured receiver calls inside anonymous functions passed to inline calls (upstream runs this with a configured option; here with the defaults)
package c070

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

inline fun immediately(block: () -> Unit) = block()

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        immediately(fun() {
            focusRequester.requestFocus()
        })
    }
}
