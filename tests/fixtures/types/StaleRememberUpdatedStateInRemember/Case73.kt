package case73

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    val latest = rememberUpdatedState(value)
    val v = remember(latest.value) { latest.value + 1 }
    val w = remember(value) { latest.value + 2 }
    val x = remember { latest.value.plus(3) }
}
