package c63

import kotlinx.coroutines.flow.*

suspend fun foo() {
    flowOf(1, 2, 3)
        .onEach { println(it) }
        .collect()
}
