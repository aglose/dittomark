package c61

import kotlinx.coroutines.flow.*

fun foo() {
    flowOf(1, 2, 3)
        .onEach { println(it) }
}
