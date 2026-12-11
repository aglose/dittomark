package case57

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit, flag: Boolean) {
    val latest by rememberUpdatedState(onDismiss)
    val holder = remember { if (flag) Holder(latest) else null }
}

class Holder(val onDismiss: () -> Unit)
