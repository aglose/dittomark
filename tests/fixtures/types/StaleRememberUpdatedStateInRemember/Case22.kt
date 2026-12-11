package case22

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val keys = arrayOf(onDismiss)
    val holder = retain(*keys) {
        Holder(latestOnDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
