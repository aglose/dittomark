package case30

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Model(val callbacks: Callbacks)
class Callbacks(val onDismiss: () -> Unit)

@Composable
fun Example(model: Model) {
    val latestOnDismiss by rememberUpdatedState(model.callbacks.onDismiss)
    val holder = remember(model.callbacks.onDismiss) {
        Holder(latestOnDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
