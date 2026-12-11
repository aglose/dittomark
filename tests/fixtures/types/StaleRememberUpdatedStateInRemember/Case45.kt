package case45

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit, items: List<Int>) {
    val latest by rememberUpdatedState(onDismiss)
    items.forEach {
        val holder = remember { Holder(latest) }
    }
}

class Holder(val onDismiss: () -> Unit)
