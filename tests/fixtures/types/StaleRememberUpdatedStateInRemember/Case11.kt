package case11

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit, other: () -> Unit, condition: Boolean) {
    val latest by rememberUpdatedState(onDismiss)
    if (condition) {
        val latest by rememberUpdatedState(other)
    }
    val holder = remember {
        Holder(latest)
    }
}

class Holder(val onDismiss: () -> Unit)
