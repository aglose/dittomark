package case16

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val keys = arrayOf(onDismiss)
    keys[0] = {}
    val holder = remember(keys = keys, calculation = {
        Holder(latestOnDismiss)
    })
}

class Holder(val onDismiss: () -> Unit)
