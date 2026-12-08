package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before12() {
    remember(doSomething()) { 1 }
}

val notUnit = remember(1) { 1 }

@Composable
fun After12() {
    remember(doSomething()) { 1 }
}
