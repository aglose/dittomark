package case65

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Screen(val onDismiss: () -> Unit) {
    @Composable
    fun Content() {
        val latest by rememberUpdatedState(onDismiss)
        val holder = remember { Holder(latest) }
    }
}

class Holder(val onDismiss: () -> Unit)
