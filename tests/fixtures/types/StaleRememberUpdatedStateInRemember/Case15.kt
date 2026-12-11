package case15

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    var keys = arrayOf(onDismiss)
    keys = arrayOf(Unit)
    val holder = remember(keys = keys, calculation = {
        Holder(latestOnDismiss)
    })
}

class Holder(val onDismiss: () -> Unit)
