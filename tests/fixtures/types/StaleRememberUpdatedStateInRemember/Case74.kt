package case74

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    val latest = rememberUpdatedState(value)
    val v = remember { latest }
    val w = remember { latest?.value }
}
