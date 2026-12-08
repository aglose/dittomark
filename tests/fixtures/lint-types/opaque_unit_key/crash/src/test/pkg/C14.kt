package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before14() {
    remember(doSomething()) { 1 }
}

enum class E(val i: Int) {
    A(remember(doSomething()) { 1 })
}

@Composable
fun After14() {
    remember(doSomething()) { 1 }
}
