package case64

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val content: @Composable () -> Unit = {
        val latest by rememberUpdatedState(onDismiss)
        val holder = remember { Holder(latest) }
    }
    content()
}

class Holder(val onDismiss: () -> Unit)
