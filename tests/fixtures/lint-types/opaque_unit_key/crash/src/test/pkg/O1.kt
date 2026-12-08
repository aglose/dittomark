package test.pkg

import androidx.compose.runtime.*


class K1 {
    @Composable
    fun m() {
        remember(doSomething()) { 1 }
    }
}

@Composable
fun A() {
    remember(doSomething()) { 1 }
}

@Composable
fun B(
    first: Int = remember(doSomething(), 1) { 1 },
    k: Int = remember(doSomething()) { 1 },
) {
    remember(doSomething()) { first + k }
}

@Composable
fun C() {
    remember(doSomething()) { 1 }
}

val lam = @Composable { remember(doSomething()) { 1 } }

class K2 {
    @Composable
    fun m() {
        remember(doSomething()) { 1 }
    }
}

val Int.ext: Int
    @Composable get() = remember(doSomething()) { 1 }
