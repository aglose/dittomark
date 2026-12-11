package case50

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(a: Int, b: Int) {
    val latestA by rememberUpdatedState(a)
    val latestB by rememberUpdatedState(b)
    val sum = remember(a) { latestA + latestB }
}
