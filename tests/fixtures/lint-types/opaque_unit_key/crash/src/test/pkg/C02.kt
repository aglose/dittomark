package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before2() {
    remember(doSomething()) { 1 }
}

@Composable
fun Def(k: Int = remember(doSomething()) { 1 }) { println(k) }

@Composable
fun After2() {
    remember(doSomething()) { 1 }
}
