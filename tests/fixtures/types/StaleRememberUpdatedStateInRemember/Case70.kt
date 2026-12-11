package case70

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

inline fun <T> myRun(crossinline block: () -> T): T = block()

@Composable
fun Example(value: Int) {
    val latest by rememberUpdatedState(value)
    val v = remember { myRun { latest } }
}
