package case21

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val inputs = arrayOf(onDismiss)
    val holder = rememberSaveable(inputs = inputs, init = {
        Holder(latestOnDismiss)
    })
}

class Holder(val onDismiss: () -> Unit)
