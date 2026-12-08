package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before13() {
    remember(doSomething()) { 1 }
}

@Composable
fun Loop() {
    for (i in remember(doSomething()) { listOf(1) }) println(i)
}

@Composable
fun After13() {
    remember(doSomething()) { 1 }
}
