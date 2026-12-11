package case08

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit, onConfirm: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val latestOnConfirm by rememberUpdatedState(onConfirm)
    val dismissHolder = rememberSaveable {
        Holder(latestOnDismiss)
    }
    val confirmHolder = retain {
        Holder(latestOnConfirm)
    }
}

class Holder(val callback: () -> Unit)
