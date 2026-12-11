package case09

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(key: String, onDismiss: () -> Unit) {
    val latestKey by rememberUpdatedState(key)
    val holder = rememberSaveable(key = key, calculation = {
        Holder(latestKey.length)
    })
}

class Holder(val length: Int)
