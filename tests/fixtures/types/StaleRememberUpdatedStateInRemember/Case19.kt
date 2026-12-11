package case19

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val keys = arrayOf(onDismiss)
    run {
        val keys = arrayOf(Unit)
        keys[0] = Unit
    }
    val holder = remember(keys = keys, calculation = {
        Holder(latestOnDismiss)
    })
}

class Holder(val onDismiss: () -> Unit)
