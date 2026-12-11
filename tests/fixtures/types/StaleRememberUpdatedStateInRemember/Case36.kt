package case36

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: () -> Unit) {
    val holder = remember {
        val latestOnDismiss by rememberUpdatedState(onDismiss)
    }
}
