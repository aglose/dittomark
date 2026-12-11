package case52

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest by rememberUpdatedState(onDismiss)

    @Composable
    fun Inner() {
        val holder = remember { Holder(latest) }
    }
    Inner()
}

class Holder(val onDismiss: () -> Unit)
