package case06

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by androidx.compose.runtime.rememberUpdatedState(onDismiss)
    val holder = remember {
        Holder(latestOnDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
