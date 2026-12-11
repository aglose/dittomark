package case47

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest by rememberUpdatedState(onDismiss)
    val holder = remember(arrayOf(onDismiss)) {
        Holder(latest)
    }
}

class Holder(val onDismiss: () -> Unit)
