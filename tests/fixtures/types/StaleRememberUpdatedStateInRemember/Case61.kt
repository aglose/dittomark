package case61

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest by rememberUpdatedState(onDismiss)
    val keys = arrayOf<Any?>(onDismiss)
    val holder = remember(keys = keys, calculation = { Holder(latest) })
    keys[0] = Unit
}

class Holder(val onDismiss: () -> Unit)
