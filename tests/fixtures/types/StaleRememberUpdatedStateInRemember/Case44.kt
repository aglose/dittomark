package case44

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Wrapper(content: @Composable () -> Unit) {
    content()
}

@Composable
fun Example(onDismiss: () -> Unit) {
    Wrapper {
        val latest by rememberUpdatedState(onDismiss)
        val holder = remember { Holder(latest) }
    }
}

class Holder(val onDismiss: () -> Unit)
