// reports configured receiver calls inside transitively unused local functions (upstream runs this with a configured option; here with the defaults)
package c062

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun update() = Unit

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun unused() {
            helper()
        }
        fun helper() {
            focusRequester.requestFocus()
        }
        update()
    }
}
