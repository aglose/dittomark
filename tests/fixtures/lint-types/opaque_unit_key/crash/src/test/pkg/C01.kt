package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before1() {
    remember(doSomething()) { 1 }
}

val topLevel = key(doSomething()) { 1 }

@Composable
fun After1() {
    remember(doSomething()) { 1 }
}

fun doSomething() {}
