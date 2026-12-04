package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- UnnecessaryInitOnArray ---
fun arrays2(n: Int) {
    val a = arrayOf(IntArray(n) { 0 })
    val b = Array(n) { IntArray(n) { 0 } }
    val c = IntArray(n) { 0 }.let { IntArray(n) { 0 } }
    val d = IntArray(n) {
        0
    }
    val e = IntArray(n)
    { 0 }
    val f = IntArray(n) /* c */ { 0 }
    val g = BooleanArray(n) { false || false }
    val h = BooleanArray(n) { (false) }
    val i = CharArray(n) { '\u0000' }
    val j = CharArray(n) { '\U0000' }
    val k = CharArray(n) { "\u0000" }
    val l = LongArray(n) { 0L } + LongArray(n) { 0 }
    val m = FloatArray(n) { 0.0f }.also { }
    val o = UByteArray(n) { 0u }.also { }
    val p = IntArray(n, init = { 0 })
    val q = IntArray(n) { -> 0 }
    val r = IntArray(n) { i: Int -> 0 }
    val s = IntArray(n) { @Suppress("x") 0 }
    val t = IntArray(n) { l@ 0 }
    val u = IntArray(size = n) { 0 }
    val v = IntArray(n) { 0 } { 0 }
    val w = IntArray(n) @Suppress("x") { 0 }
    val x = IntArray(n, @Suppress("x") { 0 })
    val y = IntArray(n, { 1 }) { 0 }
    val z = IntArray(n, { 0 }) { 1 }
}
