// allows calls on configured receiver types (upstream runs this with a configured option; here with the defaults)
package c056

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun FocusRequester.requestFocusSafely() = Unit

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        focusRequester.requestFocus()
    }
    LaunchedEffect(Unit) {
        focusRequester.requestFocusSafely()
    }
}
