package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before5() {
    remember(doSomething()) { 1 }
}

@Composable
fun Destr() {
    val (a, b) = remember(doSomething()) { Pair(1, 2) }
    println(a + b)
}

@Composable
fun After5() {
    remember(doSomething()) { 1 }
}
