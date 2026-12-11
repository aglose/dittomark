package case31

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Model(val onDismiss: () -> Unit)

@Composable
fun Example(model: Model, other: Model) {
    val latestOnDismiss by rememberUpdatedState(model.onDismiss)
    val holder = remember {
        val model = other
        remember(model.onDismiss) {
            Holder(latestOnDismiss)
        }
    }
}

class Holder(val onDismiss: () -> Unit)
