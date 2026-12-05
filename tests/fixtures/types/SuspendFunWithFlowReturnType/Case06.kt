package c6

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.yield

class ValuesRepository {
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
}
