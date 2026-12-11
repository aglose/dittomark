package case07

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit, other: Any) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val holder = remember(calculation = {
        Holder(latestOnDismiss)
    }, keys = arrayOf(other))
}

class Holder(val onDismiss: () -> Unit)
