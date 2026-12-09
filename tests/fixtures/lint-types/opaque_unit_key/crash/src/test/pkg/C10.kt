package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before10() {
    remember(doSomething()) { 1 }
}

@Composable
fun exprBody() = remember(doSomething()) { 1 }

@Composable
fun After10() {
    remember(doSomething()) { 1 }
}
