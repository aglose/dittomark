package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before3() {
    remember(doSomething()) { 1 }
}

@Composable
fun LocalDef() {
    @Composable fun loc(k: Int = remember(doSomething()) { 1 }) { println(k) }
    loc()
}

@Composable
fun After3() {
    remember(doSomething()) { 1 }
}
