package test.shadow

import androidx.compose.runtime.*

// Same-package declarations win over the star import of the runtime.
interface State<T> {
    val value: T
}

class Fake : State<Int> {
    override val value = 0
}

fun mutableStateListOf(): Int = 1

@Composable
fun SamePackageWins() {
    val a = Fake()
    val b = object : State<Int> {
        override val value = 0
    }
    val c = mutableStateListOf()
    val d = mutableStateMapOf<Int, Int>()
    val e = object : androidx.compose.runtime.State<Int> {
        override val value = 0
    }
}
