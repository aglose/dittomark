package case40

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest = rememberUpdatedState(onDismiss)
    val holder = remember(latest) {
        Holder(latest.value)
    }
}

class Holder(val onDismiss: () -> Unit)
