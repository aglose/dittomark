package case29

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Model(val onDismiss: () -> Unit)

@Composable
fun Example(model: Model) {
    val latestOnDismiss by rememberUpdatedState(model.onDismiss)
    val holder = remember(model.onDismiss) {
        Holder(latestOnDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
