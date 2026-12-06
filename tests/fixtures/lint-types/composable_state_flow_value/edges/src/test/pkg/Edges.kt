package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.key
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach

fun <T> Flow<T>.nullableOp(): Flow<T>? = this
fun <T> Flow<T>?.onNullable(): Flow<T> = flowOf()
fun <F : Flow<Int>> F.bounded(): F = this
fun Flow<Int>.toShared(): SharedFlow<Int> = TODO()

class BodyStateFlow : StateFlow<Int> by MutableStateFlow(0) {
    override val value: Int get() = 1
    @Composable
    fun Inside() {
        value
        this.value
    }
}

interface Model {
    val state: StateFlow<Int>
    val value: Int
}

@Composable
fun Edges(flow: Flow<Int>, sf: StateFlow<Int>?, msf: MutableStateFlow<Int>, model: Model, n: Flow<Int>?) {
    msf.value = 2
    msf.value += 1
    sf?.value
    sf!!.value
    model.state.value
    model.value
    with(msf) { value }
    msf.apply { value }
    val r = msf::value
    flow.nullableOp()
    n.onNullable()
    flow.bounded()
    flow.toShared()
    n?.map { it }
    flowOf(1).map { it }.onEach { }
    flow.map { it }.let { it }
    key(1) { sf.value }
    CompositionLocalProvider { msf.value }
    if (msf.value > 0) {
        msf.value
    }
    when (val v = msf.value) { else -> v }
    for (i in 0 until msf.value) {}
    try { msf.value } finally { msf.value }
}

@Composable
fun Defaults(sf: StateFlow<Int>, v: Int = sf.value) {}

class WithInit(sf: StateFlow<Int>) {
    init { sf.value }
    constructor(sf: StateFlow<Int>, x: Int) : this(sf) { sf.value }
}

enum class E(val v: Int) { A(MutableStateFlow(1).value) }

@Composable
fun Lambdas(sf: StateFlow<Int>) {
    val a: () -> Unit = { sf.value }
    val b: (@Composable () -> Unit)? = { sf.value }
    val d = @Composable fun() { sf.value }
    Runnable { sf.value }
    object : Runnable { override fun run() { sf.value } }
}
