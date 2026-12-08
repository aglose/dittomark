package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before9() {
    remember(doSomething()) { 1 }
}

val lam = @Composable { remember(doSomething()) { 1 } }

@Composable
fun After9() {
    remember(doSomething()) { 1 }
}
