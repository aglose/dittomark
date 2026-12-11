// allows initialized configured receiver references with unreachable overwrites (upstream runs this with a configured option; here with the defaults)
package c078

import androidx.compose.runtime.*

class FocusRequester {
    fun requestFocus() = Unit
}

@Composable
fun Example(focusRequester: FocusRequester) {
    LaunchedEffect(Unit) {
        var callback: () -> Unit = focusRequester::requestFocus
        val unused = { callback = {} }
        callback()
    }
}
