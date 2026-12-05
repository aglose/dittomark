package c12

import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

fun flowValues(): Flow<Long> {
    return flowOf(1L, 2L, 3L)
}

fun stateFlowValues(): StateFlow<Long> {
    return MutableStateFlow(value = 1L)
}

fun mutableStateFlowValues(): MutableStateFlow<Long> {
    return MutableStateFlow(value = 1L)
}
