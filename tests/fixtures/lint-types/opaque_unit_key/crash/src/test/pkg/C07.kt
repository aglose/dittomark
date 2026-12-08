package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before7() {
    remember(doSomething()) { 1 }
}

class Ctor(val x: Int = remember(doSomething()) { 1 })

@Composable
fun After7() {
    remember(doSomething()) { 1 }
}
