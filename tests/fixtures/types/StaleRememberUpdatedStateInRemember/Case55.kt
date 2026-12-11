package case55

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Model(val onDismiss: () -> Unit)

@Composable
fun Example(model: Model) {
    val latest = rememberUpdatedState(model.onDismiss)
    val holder = remember(model.onDismiss) { Holder(latest.value) }
}

class Holder(val onDismiss: () -> Unit)
