package c10

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

fun doSomething1(block: suspend () -> Flow<Long>) {
    TODO()
}
fun doSomething2(block: suspend () -> StateFlow<Long>) {
    TODO()
}

fun doSomething3(block: suspend () -> MutableStateFlow<Long>) {
    TODO()
}
