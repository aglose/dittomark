package case76

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    val latest by rememberUpdatedState(value)
    val v = remember {
        val local = object {
            fun read() = latest
            val now = latest
        }
        local
    }
}
