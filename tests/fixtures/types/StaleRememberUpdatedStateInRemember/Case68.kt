package case68

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(name: String) {
    val latest by rememberUpdatedState(name)
    val label = remember { "Hello $latest" }
}
