package c11

import kotlinx.coroutines.delay

suspend fun delayValue(value: Long): Long {
    delay(1_000L)
    return value
}

suspend fun delayValue2(value: Long) = value.apply { delay(1_000L) }

suspend fun Long.delayValue3(): Long {
    delay(1_000L)
    return this
}

suspend fun Long.delayValue4() = this.apply { delay(1_000L) }

interface ValueRepository {
    suspend fun getValue(): Long
}

class ValueRepository2 {
    suspend fun getValue(): Long {
        delay(1_000L)
        return 5L
    }
}

class ValueRepository3 {
    suspend fun getValue() = 5L.apply { delay(1_000L) }
}
