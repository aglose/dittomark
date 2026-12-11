package case26

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val holder = remember {
        val captured = latestOnDismiss
        Holder(captured)
    }
}

class Holder(val onDismiss: () -> Unit)
