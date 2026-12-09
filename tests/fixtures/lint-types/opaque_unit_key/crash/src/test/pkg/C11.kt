package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before11() {
    remember(doSomething()) { 1 }
}

@Composable
fun LocalDelegate() {
    val v by remember(doSomething()) { mutableStateOf(1) }
    println(v)
}

@Composable
fun After11() {
    remember(doSomething()) { 1 }
}
