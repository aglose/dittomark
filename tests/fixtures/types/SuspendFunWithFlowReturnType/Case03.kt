package c3

import kotlinx.coroutines.yield

suspend fun flowValues(): kotlinx.coroutines.flow.Flow<Long> {
    yield()
    return kotlinx.coroutines.flow.flowOf(1L, 2L, 3L)
}

suspend fun stateFlowValues(): kotlinx.coroutines.flow.StateFlow<Long> {
    yield()
    return kotlinx.coroutines.flow.MutableStateFlow(value = 1L)
}

suspend fun mutableStateFlowValues(): kotlinx.coroutines.flow.MutableStateFlow<Long> {
    yield()
    return kotlinx.coroutines.flow.MutableStateFlow(value = 1L)
}
