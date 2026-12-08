package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before19() {
    remember(doSomething()) { 1 }
}

val ifInit = if (true) remember(doSomething()) { 1 } else 0

@Composable
fun After19() {
    remember(doSomething()) { 1 }
}
