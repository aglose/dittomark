package own1

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.FlowCollector
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.map

typealias Stream = Flow<Int>
typealias Numbers<T> = Flow<T>

class MyFlow : Flow<Int> {
    override suspend fun collect(collector: FlowCollector<Int>) {}
}

interface Source {
    suspend fun nullable(): Flow<Int>?
    suspend fun alias(): Stream
    suspend fun aliasGeneric(): Numbers<String>
    suspend fun shared(): SharedFlow<Int>
    suspend fun custom(): MyFlow
    suspend fun listOfFlows(): List<Flow<Int>>
    suspend fun unit()
    suspend fun any(): Any
    suspend fun nothing(): Nothing
    suspend fun withDefault(x: Int = 1): Flow<Int>
}

abstract class Base {
    abstract suspend fun abstractFlow(): Flow<Int>
    open suspend fun openFlow(): Flow<Int> = emptyFlow()
    suspend fun inferredEmpty() = emptyFlow<Int>()
    suspend fun inferredBuilder() = flow { emit(1) }
    suspend fun inferredMapped(f: Flow<Int>) = f.map { it + 1 }
    suspend fun inferredNullable(f: Flow<Int>?) = f?.map { it + 1 }
    suspend fun inferredIf(c: Boolean, f: Flow<Int>) = if (c) f else emptyFlow()
    suspend fun inferredShared(m: MutableSharedFlow<Int>) = m
    suspend fun inferredState(s: StateFlow<Int>) = s.value
    suspend fun inferredProperty(s: Source) = s.nullable()
    suspend fun inferredCustom() = MyFlow()
    suspend fun inferredCast(a: Any) = a as Flow<*>
}

class Impl : Base() {
    override suspend fun abstractFlow(): Flow<Int> = emptyFlow()
    override suspend fun openFlow(): Flow<Int> = emptyFlow()
    fun notSuspend(): Flow<Int> = emptyFlow()
    fun local() {
        suspend fun inner(): Flow<Int> = emptyFlow()
        val x = object {
            suspend fun innerMember(): Flow<Int> = emptyFlow()
        }
    }
    val lambda: suspend () -> Flow<Int> = { emptyFlow() }
}

suspend fun <T> generic(f: Flow<T>): Flow<T> = f
suspend fun <T : Flow<Int>> bounded(f: T): T = f
suspend fun <T> param(f: T): T = f
suspend fun Flow<Int>.ext(): Flow<Int> = this
suspend fun String.ext2(): Flow<String> = emptyFlow()
suspend infix fun Int.pair(o: Int): Flow<Int> = emptyFlow()
suspend operator fun Int.invoke(): Flow<Int> = emptyFlow()
private suspend fun priv(): Flow<Int> = emptyFlow()
internal suspend fun intern(): Flow<Int> = emptyFlow()
@Suppress("unused")
suspend fun suppressed(): Flow<Int> = emptyFlow()
@Suppress("SuspendFunWithFlowReturnType")
suspend fun suppressedByName(): Flow<Int> = emptyFlow()
@get:Deprecated("x")
val prop: Int = 1
suspend inline fun inlined(): Flow<Int> = emptyFlow()
tailrec suspend fun tail(n: Int): Flow<Int> = if (n == 0) emptyFlow() else tail(n - 1)
