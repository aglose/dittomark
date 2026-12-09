package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before6() {
    remember(doSomething()) { 1 }
}

class Member {
    val p = remember(doSomething()) { 1 }
}

@Composable
fun After6() {
    remember(doSomething()) { 1 }
}
