package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before16() {
    remember(doSomething()) { 1 }
}

val td by remember(doSomething()) { lazy { 1 } }

@Composable
fun After16() {
    remember(doSomething()) { 1 }
}
