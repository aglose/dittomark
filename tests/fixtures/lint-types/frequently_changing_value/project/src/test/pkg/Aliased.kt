package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.FrequentlyChangingValue as Fcv

class AliasedState {
    @get:Fcv val a: Int get() = 1
    @get:[Fcv] val b: Int get() = 1
    val c: Int
        @Fcv @Suppress("x") get() = 1
    @Fcv fun d(): Int = 1
    val e: Int = 0
    val `f g`: Int @Fcv get() = 1
}

@Composable
fun AliasedUses(s: AliasedState) {
    s.a
    s.b
    s.c
    s.d()
    s.e
    s.`f g`
    with(s) {
        a + b
    }
    s.apply { c }
    s.also { it.d() }
}
