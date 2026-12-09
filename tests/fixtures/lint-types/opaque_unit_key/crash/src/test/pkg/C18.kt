package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before18() {
    remember(doSomething()) { 1 }
}

class Init {
    val p: Int
    init {
        p = remember(doSomething()) { 1 }
    }
}

@Composable
fun After18() {
    remember(doSomething()) { 1 }
}
