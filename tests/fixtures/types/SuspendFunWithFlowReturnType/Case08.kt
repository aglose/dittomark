package c8

import kotlinx.coroutines.flow.asFlow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.yield

suspend fun Long.flowValues(): Flow<Long> {
    yield()
    return (0..this).asFlow()
}

suspend fun Long.stateFlowValues(): StateFlow<Long> {
    yield()
    return MutableStateFlow(value = this)
}

suspend fun Long.mutableStateFlowValues(): MutableStateFlow<Long> {
    yield()
    return MutableStateFlow(value = this)
}
