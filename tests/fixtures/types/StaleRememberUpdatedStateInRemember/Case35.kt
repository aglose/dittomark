package case35

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

interface Callback {
    val isEnabled: Boolean
}

@Composable
fun Example(onDismiss: () -> Unit) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val callback = remember {
        object : Callback {
            override val isEnabled: Boolean
                get() = latestOnDismiss.hashCode() > 0
        }
    }
}
