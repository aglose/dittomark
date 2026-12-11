package case77

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(value: Int) {
    val latest by rememberUpdatedState(value)
    val v = remember {
        fun() { latest }
        listOf(1).forEach { latest }
        sequenceOf(1).map { latest }
    }
}
