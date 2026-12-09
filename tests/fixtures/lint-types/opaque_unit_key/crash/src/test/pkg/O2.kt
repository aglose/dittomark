package test.pkg

import androidx.compose.runtime.*

class K3 {
    @Composable
    fun m() {
        remember(doSomething()) { 1 }
    }
}

@Composable
fun A2() {
    remember(doSomething()) { 1 }
}

class K4 {
    val p = remember(doSomething()) { 1 }
}

class K5 {
    @Composable
    fun m() {
        remember(doSomething()) { 1 }
    }
}

@Composable
fun C2() {
    remember(doSomething()) { 1 }
}
