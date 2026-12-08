package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember as r
import test.other.remember

@Composable
fun AliasPlusOther() {
    r(doSomething()) { 1 }
    remember(doSomething()) { 1 }
}

class Holder2 {
    fun remember(key1: Any?, calculation: () -> Int): Int = calculation()

    @Composable
    fun inside() {
        r(doSomething()) { 1 }
        remember(doSomething()) { 1 }
    }
}
