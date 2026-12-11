package case49

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    val latest by rememberUpdatedState(value)
    val all = remember { buildList { add(latest) } }
}
