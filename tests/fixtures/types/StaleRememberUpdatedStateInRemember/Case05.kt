package case05

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss = rememberUpdatedState(onDismiss)
    val holder = remember(latestOnDismiss.value) {
        Holder(latestOnDismiss.value)
    }
}

class Holder(val onDismiss: () -> Unit)
