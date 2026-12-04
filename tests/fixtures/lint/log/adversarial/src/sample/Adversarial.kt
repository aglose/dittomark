package sample

import android.util.Log

const val LONG = "ThisTagIsMuchLongerThanTwentyThree"
const val T1 = "t1"
const val T2 = "t2"

fun foo(): String = "x"
open class Base(val i: Int) { constructor() : this(0) }

// UAST visits these twice.
class A(val p: Int = Log.d(LONG, foo())) : Base(Log.i(LONG, foo())) {
    init { Log.d(LONG, foo()) }
    init { if (Log.isLoggable(T1, Log.DEBUG)) Log.i(T2, "m") }
}
class B(val p: Int = 0, val q: Int = 1) { init { Log.v(LONG, foo()) } }
fun lit() = object : Base(Log.d(LONG, foo())) {}
@JvmInline value class V(val i: Int) { init { Log.d(LONG, foo()) } }
class Once(val p: Int) { init { Log.d(LONG, foo()) } }

class C {
    val x = run { if (Log.isLoggable(T1, Log.DEBUG)) Log.d(T2, foo()) }
    val y: Int get() { if (Log.isLoggable(T1, Log.WARN)) return Log.d(T1, foo()); return 0 }
    fun f(b: Boolean, n: Int) {
        when {
            Log.isLoggable(T1, Log.INFO) -> Log.d(T2, foo())
            b -> Log.d(LONG, foo())
        }
        when (n) {
            in 1..2 -> Log.d(T1, foo())
            !is Int -> Log.d(T1, foo())
        }
        if (b) Log.d(T1, foo()) else if (Log.isLoggable(T1, Log.ERROR)) Log.e(T2, foo())
        val s = n.takeIf { Log.isLoggable(T1, Log.DEBUG) }?.let { Log.d(T1, foo()) }
        fun local() { if (Log.isLoggable(T1, Log.VERBOSE)) Log.v(T2, foo()) }
        b && Log.d(T1, foo()) > 0
        n.also { Log.d(tag = LONG, msg = foo()) }
        Log.println(Log.DEBUG, LONG, foo())
        if (Log.isLoggable(T1, Log.DEBUG)) Log.println(Log.INFO, T2, foo())
        if (Log.isLoggable(T1, Log.DEBUG)) { Log.d(T1, foo()); Log.w(T1, foo()) }
        @Suppress("x") Log.d(LONG, foo())
        Log.d("$LONG!", foo())
        android.util.Log.d(LONG, foo())
    }
}
