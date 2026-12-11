package case62

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest by rememberUpdatedState(onDismiss)
    val holder = remember { Holder(onDismiss = latest) }
}

class Holder(val onDismiss: () -> Unit)
