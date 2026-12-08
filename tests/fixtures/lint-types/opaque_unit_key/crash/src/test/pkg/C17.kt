package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before17() {
    remember(doSomething()) { 1 }
}

object O {
    val p = run { remember(doSomething()) { 1 } }
}

@Composable
fun After17() {
    remember(doSomething()) { 1 }
}
