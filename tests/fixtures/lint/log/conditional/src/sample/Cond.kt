package sample

import android.util.Log
import android.util.Log.d
import android.util.Log.DEBUG
import android.util.Log as L

const val T1 = "t1"
const val T2 = "t2"
val V1 = "v1"

class Cond(val x: Int) {
    val prop = "p"
    private val priv = "q"
    companion object { const val CT = "ct"; val CV = "cv" }
    init { Log.d(T1, foo()) }
    val f1 = { Log.d(T1, foo()) }
    fun g(p: String, b: Boolean) {
        Log.d(T1, "$p")
        Log.d(T1, "${p}")
        Log.d(T1, "$T2")
        Log.d(T1, "$V1")
        Log.d(T1, "a$T2")
        Log.d(T1, "a" + V1)
        Log.d(T1, "a" + CT)
        Log.d(T1, "a" + CV)
        Log.d(T1, CT)
        Log.d(T1, Cond.CT)
        Log.d(T1, Cond.CV)
        Log.d(T1, priv)
        Log.d(T1, this.priv)
        Log.d(T1, 1.toString())
        Log.d(T1, "a\tb")
        Log.d(T1, """raw""")
        Log.d(T1, "")
        Log.d(T1, p + p)
        Log.d(T1, if (b) "a" else "b")
        d(T1, foo())
        L.d(T1, foo())
        if (Log.isLoggable(prop, Log.DEBUG)) Log.d(priv, foo())
        if (Log.isLoggable(this.prop, Log.DEBUG)) Log.d(CT, foo())
        if (Log.isLoggable(Cond.CT, DEBUG)) Log.i(V1, foo())
        if (Log.isLoggable(p, L.DEBUG)) Log.i(Cond.CT, foo())
        if (Log.isLoggable(CT, Log.ASSERT)) Log.w(CT, foo())
        if (Log.isLoggable("a\tb", Log.DEBUG)) Log.d("""raw""", foo())
        if (Log.isLoggable("", Log.DEBUG)) Log.d("a$p", foo())
        if (Log.isLoggable(T1, Log.DEBUG)) Log.d(T1, foo()) else Log.d(T2, foo())
        if (b) {} else if (Log.isLoggable(T1, Log.DEBUG)) Log.d(T2, foo())
        if (Log.d(T1, foo()) > 0) {}
        if ((Log.isLoggable(T1, Log.DEBUG))) Log.d(T2, foo())
        if (Log.isLoggable(T1, Log.DEBUG) && b) Log.d(T2, foo())
        if (!b) Log.d(T1, foo())
        if (false) Log.d(T1, foo())
        when (x) { else -> Log.d(T1, foo()) }
        when (x) { 1, 2 -> Log.d(T1, foo()) }
        when { true -> Log.d(T1, foo()) }
        val v = if (b) Log.d(T1, foo()) else 0
        try { if (b) Log.d(T1, foo()) } finally {}
        if (b) for (i in 0..1) Log.d(T1, foo())
        if (b) p.let { Log.d(T1, foo()) }
        if (b) Log.d(T1, foo()).let { }
        Log.d(T1, foo()).toString()
        Log.d(T1, msg = foo())
        Log.d(T1, "a" + p + T2)
        Log.d(T1, "a" + p.trim())
        Log.d(T1, "a${p.trim()}")
        Log.d(T1, "a${foo()}")
        Log.d(T1, "a$this")
        Log.d(T1, p.trim())
        Log.d(T1, foo().trim())
        Log.d(T1, ("a" + T2))
        Log.d(T1, ("a" + p))
        Log.d(T1, Holder.OC)
        Log.d(T1, Holder.OV)
        Log.d(T1, Holder.PV)
        Log.d(T1, Holder.JV)
        Log.d(T1, this.prop)
        listOf(1).forEach { i -> Log.d(T1, "a$i") }
        for (i in 0..2) Log.d(T1, "a$i")
    }
    fun foo() = "x"
    val g2 get() = if (true) Log.d(T1, foo()) else 0
}

object Holder {
    const val OC = "oc"
    val OV = "ov"
    private val PV = "pv"
    @JvmField val JV = "jv"
    fun h() { Log.d(T1, PV); Log.d(T1, Holder.PV); Log.d(T1, this.PV) }
}

val top = { Log.d(T1, "x" + Cond(1).foo()) }
fun h() = if (V1 == "") Log.d(T1, V1 + 1) else 0
