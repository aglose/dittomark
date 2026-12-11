package case75

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int, other: Int) {
    val latest by rememberUpdatedState(value)
    val keys = arrayOf<Any?>(other)
    val v = remember(*keys) { latest }
    val u = remember(keys) { latest }
}
