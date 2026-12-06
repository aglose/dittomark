package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map

fun <T> Flow<T>.myOp(): Flow<T> = this
fun <T> StateFlow<T>.toFlow(): Flow<T> = this
fun Flow<Int>.notOp(): Int = 1
fun <T> T.generic(): T = this
@Composable fun <T> Flow<T>.composableOp(): Flow<T> = this

@Composable
fun Wrapper(content: @Composable () -> Unit) { content() }

@Composable
fun NullableWrapper(content: (@Composable () -> Unit)?) { content?.invoke() }

fun Plain(content: () -> Unit) { content() }

inline fun InlinePlain(content: () -> Unit) { content() }
inline fun CrossInline(crossinline content: () -> Unit) { Plain { content() } }
inline fun NoInline(noinline content: () -> Unit) { content() }

class MyStateFlow(override val value: Int) : StateFlow<Int> by MutableStateFlow(value)

@Composable
fun Test(flow: Flow<Int>, sf: StateFlow<Int>, msf: MutableStateFlow<Int>, my: MyStateFlow) {
    flow.map { it + 1 }
    flow.filter { true }
    flow.myOp()
    flow.myOp().myOp()
    sf.toFlow()
    flow.notOp()
    flow.generic()
    flow.composableOp()
    sf.value
    msf.value
    my.value
    val x = sf.value
    run { sf.value }
    InlinePlain { sf.value }
    CrossInline { sf.value }
    NoInline { sf.value }
    Plain { sf.value }
    LaunchedEffect(Unit) { sf.value; flow.myOp() }
    remember { sf.value }
    remember { flow.myOp() }
    Wrapper { sf.value; flow.myOp() }
    NullableWrapper { sf.value }
    val l = { sf.value }
    val c: @Composable () -> Unit = { sf.value }
    val c2 = @Composable { sf.value }
    val obj = object { val v = sf.value; fun f() = sf.value }
    listOf(1).forEach { sf.value }
    fun local() = sf.value
    val y by lazy { sf.value }
}

fun notComposable(sf: StateFlow<Int>, flow: Flow<Int>) {
    sf.value
    flow.myOp()
    Wrapper2 { sf.value }
}

fun Wrapper2(content: @Composable () -> Unit) {}

val composableProp: Int
    @Composable get() = MutableStateFlow(1).value

class Holder(val sf: StateFlow<Int>) {
    @Composable
    fun Member() { sf.value }
    val prop = sf.value
}
