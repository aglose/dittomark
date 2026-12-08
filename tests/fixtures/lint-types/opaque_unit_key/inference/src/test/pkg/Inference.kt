package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember

fun doSomething() {}
fun over(x: Int) {}
fun over(x: String): Int = x.length
fun <T> pick(a: T, b: T): T = a
fun <T> first(vararg xs: T): T = xs[0]

class M {
    fun act(): Int = 1
}
fun M.act() {}
fun M.extOnly() {}

class Ctor2 {
    companion object {
        operator fun invoke(x: Int) {}
    }
}

object Inv {
    operator fun invoke() {}
}

val lazyUnit = lazy { doSomething() }

@Composable
fun Inference(m: M, c: Boolean, a: Any) {
    remember(over(1)) { 1 }
    remember(over("a")) { 1 }
    remember(pick(doSomething(), 1)) { 1 }
    remember(pick(doSomething(), Unit)) { 1 }
    remember(first(doSomething(), 1)) { 1 }
    remember(m.act()) { 1 }
    remember(m.extOnly()) { 1 }
    remember(Ctor2()) { 1 }
    remember(Ctor2(1)) { 1 }
    remember(Inv()) { 1 }
    remember(lazyUnit.value) { 1 }
    remember(mapOf(1 to Unit)[1]) { 1 }
    remember(Unit.takeIf { c }) { 1 }
    remember(Pair(doSomething(), 1).first) { 1 }
    remember(Runnable { }.run()) { 1 }
    remember(when { c -> doSomething(); else -> null }) { 1 }
    when (a) {
        is Unit -> remember(a) { 1 }
    }
    var u: Any = 1
    u = Unit
    remember(u) { 1 }
    println(u)
}

@Composable
fun Literals() {
    remember(Unit!!) { 1 }
    remember(Unit ?: Unit) { 1 }
    remember(Unit as Unit) { 1 }
    remember(Unit.let { Unit }) { 1 }
    remember(@Suppress("x") Unit) { 1 }
    remember(label@ Unit) { 1 }
    remember(((Unit))) { 1 }
    remember(kotlin.Unit.toString()) { 1 }
    val f: @Composable Unit.() -> Unit = { remember(this) { 1 } }
    Unit.f()
}
