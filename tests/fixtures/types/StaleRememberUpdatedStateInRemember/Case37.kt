package case37

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val holder = remember {
        Holder(latestOnDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
