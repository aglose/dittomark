package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before8() {
    remember(doSomething()) { 1 }
}

val nested = 1 + remember(doSomething()) { 1 }

@Composable
fun After8() {
    remember(doSomething()) { 1 }
}
