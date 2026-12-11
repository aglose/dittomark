// reports configured receiver calls inside local function references passed as arguments (upstream runs this with a configured option; here with the defaults)
package c060

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun register(callback: () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        fun helper() {
            focusRequester.requestFocus()
        }
        register(::helper)
        update()
    }
}
