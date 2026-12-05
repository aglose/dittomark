package c5

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

interface ValuesRepository {
    suspend fun flowValues(): Flow<Long>
    suspend fun stateFlowValues(): StateFlow<Long>
    suspend fun mutableStateFlowValues(): MutableStateFlow<Long>
}
