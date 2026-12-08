package test.pkg

import androidx.compose.runtime.*

fun doSomething() {}

fun remember(key1: Any?, key2: Any?, key3: Any?, key4: Any?, calculation: () -> Int): Int = calculation()

@Composable
fun Shadowed() {
    remember(1, 2, 3, 4) { 1 }
    remember(1, 2, 3, doSomething()) { 1 }
    remember(1, 2, 3, 4, doSomething()) { 1 }
    remember(doSomething()) { 1 }
    LaunchedEffect(doSomething()) {}
}
