package case71

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    run {
        val latest by rememberUpdatedState(value)
        val v = remember { latest + 1 }
    }
}
