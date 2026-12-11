package case67

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Screen(val onDismiss: () -> Unit) {
    val holder: Holder
        @Composable get() {
            val latest by rememberUpdatedState(onDismiss)
            return remember { Holder(latest) }
        }
}

class Holder(val onDismiss: () -> Unit)
