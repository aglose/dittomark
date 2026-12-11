package case63

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int, items: List<Int>) {
    val latest by rememberUpdatedState(value)
    val all = remember { items.map { latest -> latest + 1 } }
}
