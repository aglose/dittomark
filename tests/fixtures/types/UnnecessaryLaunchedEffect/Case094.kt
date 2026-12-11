// reports configured receiver references passed as arguments (upstream runs this with a configured option; here with the defaults)
package c094

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

fun register(callback: () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        register(focusRequester::requestFocus)
        update()
    }
}
