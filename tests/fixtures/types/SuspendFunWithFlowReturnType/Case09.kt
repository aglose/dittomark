package c9

import kotlinx.coroutines.flow.asFlow
import kotlinx.coroutines.flow.MutableStateFlow

suspend fun Long.flowValues() = (0..this).asFlow()
suspend fun Long.mutableStateFlowValues() = MutableStateFlow(value = this)
