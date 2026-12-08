package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.StateFactoryMarker

typealias SFM = StateFactoryMarker

@SFM
fun aliasMarked(): State<Int> = mutableStateOf(0)

@StateFactoryMarker
infix fun Int.st(o: Int): State<Int> = mutableStateOf(this + o)

class Box(val i: Int) {
    @StateFactoryMarker
    operator fun get(i: Int): State<Int> = mutableStateOf(i)

    @StateFactoryMarker
    operator fun invoke(): State<Int> = mutableStateOf(i)

    @StateFactoryMarker
    operator fun unaryMinus(): State<Int> = mutableStateOf(-i)
}

inline fun Cross(crossinline b: () -> Unit) {}

inline fun NoInl(noinline b: () -> Unit) {}

fun Slot(content: @Composable () -> Unit) {}

fun Many(vararg c: @Composable () -> Unit) {}

fun <T> Gen(t: T) {}

@Composable
fun DefaultLambda(c: @Composable () -> Unit = { mutableStateOf(0) }) {}

class CtorDefault(val c: @Composable () -> Unit = { mutableStateOf(1) })

@Composable
fun Round3(box: Box) {
    val a = aliasMarked()
    val b = 1 st 2
    val c = box[1]
    val d = box()
    val e = -box
    val f = `mutableStateOf`(1)
    Cross @Composable { mutableStateOf(2) }
    NoInl(@Composable { mutableStateOf(3) })
    val g = remember @Composable { mutableStateOf(4) }
    Cross(@Suppress("x") { mutableStateOf(5) })
    Cross(@SuppressLint("UnrememberedMutableState") { mutableStateOf(6) })
    val h = (@Composable { mutableStateOf(7) })
    val i = (object : State<Int> { override val value = 0 })
    val j = @Suppress("x") object : State<Int> { override val value = 0 }
    val k = object /* c */ : State<Int> { override val value = 0 }
}

fun NotComposable() {
    Slot(content = { mutableStateOf(1) })
    Many({ mutableStateOf(2) }, { mutableStateOf(3) })
    Gen<@Composable () -> Unit> { mutableStateOf(4) }
    val v = @Composable fun() { mutableStateOf(5) }
    val w = @Suppress("x") { mutableStateOf(6) }
    val x: @Composable () -> Unit = @Suppress("x") { mutableStateOf(7) }
    val y = @Composable { -> mutableStateOf(8) }
    Slot { if (true) mutableStateOf(9) }
    Slot(if (true) { { mutableStateOf(10) } } else { {} })
}
