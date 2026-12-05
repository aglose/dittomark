package c4

import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.MutableStateFlow

suspend fun flowValues() = flowOf(1L, 2L, 3L)
suspend fun mutableStateFlowValues() = MutableStateFlow(value = 1L)
