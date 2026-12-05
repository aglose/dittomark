package c2

import kotlinx.coroutines.flow.*
import kotlinx.coroutines.yield

suspend fun flowValues(): Flow<Long> {
    yield()
    return flowOf(1L, 2L, 3L)
}

suspend fun stateFlowValues(): StateFlow<Long> {
    yield()
    return MutableStateFlow(value = 1L)
}

suspend fun mutableStateFlowValues(): MutableStateFlow<Long> {
    yield()
    return MutableStateFlow(value = 1L)
}
