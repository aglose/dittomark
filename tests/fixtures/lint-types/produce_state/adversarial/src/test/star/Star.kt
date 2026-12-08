package test.star

import androidx.compose.runtime.*

@Composable
fun Star() {
    val a = produceState(0) { }
    val b = produceState(0) { value = 1 }
    val c = produceState(0, 1) { delay2() }
}

suspend fun delay2() {}
