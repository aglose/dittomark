// reports configured receiver calls inside unused local functions (upstream runs this with a configured option; here with the defaults)
package c059

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun update() = Unit

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun unused() {
            focusRequester.requestFocus()
        }
        update()
    }
}
