package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableStateListOf

typealias Content = @Composable () -> Unit

fun SlotAlias(content: Content) {}

fun SlotNullable(content: (@Composable () -> Unit)?) {}

class Holder(val content: @Composable () -> Unit)

object Runner {
    inline operator fun invoke(block: () -> Unit) = block()
}

inline fun <T> myRemember(calc: () -> T): T = calc()

fun <T> remember(calc: () -> T): T = calc()

inline fun Wrap(content: @Composable () -> Unit) {}

@Composable
fun Inlines(list: List<Int>, x: Int?) {
    Array(3) { mutableStateOf(it) }
    List(3) { mutableStateOf(it) }
    MutableList(2) { mutableStateListOf<Int>() }
    buildList { add(mutableStateOf(0)) }
    repeat(2) { mutableStateOf(it) }
    list.forEach { mutableStateOf(it) }
    x?.let { mutableStateOf(it) }
    synchronized(this) { mutableStateOf(1) }
    Runner { mutableStateOf(2) }
    val a = myRemember { mutableStateOf(3) }
    val b = remember { mutableStateOf(4) }
    val c = try { mutableStateOf(5) } catch (e: Exception) { null }
    val d = if (x == null) mutableStateOf(6) else null
}

fun NotComposableSlots() {
    SlotAlias { mutableStateOf(1) }
    SlotNullable { mutableStateOf(2) }
    Holder { mutableStateOf(3) }
    Wrap { mutableStateOf(4) }
    val v: Content = { mutableStateOf(5) }
}

@Composable
fun Defaults(s: State<Int> = mutableStateOf(0)) {
    val d by mutableStateOf(1)
    val e by lazy { mutableStateOf(2) }
}

@Composable
fun ExprBody() = mutableStateOf(0)

@Composable
fun ReturnsLambda(): () -> State<Int> = { mutableStateOf(1) }

@Composable
fun Refs() {
    val a = ::mutableStateOf
    val b = State::class
    val c = listOf(1).map(::mutableStateOf)
}
