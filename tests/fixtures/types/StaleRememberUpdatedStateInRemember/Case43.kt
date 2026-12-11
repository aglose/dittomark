package case43

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

interface Callback {
    val value: () -> Unit
}

@Composable
fun Example(onDismiss: () -> Unit) {
    val latest by rememberUpdatedState(onDismiss)
    val callback = remember {
        object : Callback {
            override val value: () -> Unit = latest
        }
    }
}
