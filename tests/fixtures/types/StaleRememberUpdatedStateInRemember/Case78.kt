package case78

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Other(val latest: Int) {
    fun latest(): Int = latest
}

class Holder(val latest: Int)

@Composable
fun Example(value: Int, other: Other) {
    val latest by rememberUpdatedState(value)
    val a = remember { other.latest }
    val b = remember { other?.latest }
    val c = remember { other.latest() }
    val d = remember { Holder(latest = 1) }
    val e = remember { Holder(latest = latest) }
}
