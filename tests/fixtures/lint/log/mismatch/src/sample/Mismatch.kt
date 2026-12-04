package sample

import android.util.Log
import android.util.Log.DEBUG
import android.util.Log.isLoggable
import android.util.Log.INFO as LEVEL_INFO
import android.util.Log as L

private const val A = "a"
private const val B = "b"
private val PRIV = "p"
val isOn = "on"
val isnt = "no"
val url = "u"
@JvmField val JF = "jf"
internal val INT = "i"

class Mismatch(val ctor: String) {
    private val priv = "q"
    val pub = "r"
    companion object { const val CT = "ct"; val CV = "cv"; private val CP = "cp" }

    fun f(p: String, b: Boolean) {
        if (Log.isLoggable(A, Log.DEBUG)) Log.d(A, "m")
        if (Log.isLoggable(A, Log.DEBUG)) Log.d(B, "m")
        if (Log.isLoggable(A, Log.DEBUG)) Log.d(PRIV, "m")
        if (Log.isLoggable(isOn, Log.DEBUG)) Log.d(isnt, "m")
        if (Log.isLoggable(url, Log.DEBUG)) Log.d(JF, "m")
        if (Log.isLoggable(INT, Log.DEBUG)) Log.d(priv, "m")
        if (Log.isLoggable(pub, Log.DEBUG)) Log.d(CV, "m")
        if (Log.isLoggable(CP, Log.DEBUG)) Log.d(CT, "m")
        if (Log.isLoggable(Mismatch.CT, Log.DEBUG)) Log.d(CT, "m")
        if (Log.isLoggable(Mismatch.CV, Log.DEBUG)) Log.d(CT, "m")
        if (Log.isLoggable(this.pub, Log.DEBUG)) Log.d(pub, "m")
        if (Log.isLoggable(this.priv, Log.DEBUG)) Log.d(this.pub, "m")
        if (Log.isLoggable(p, Log.DEBUG)) Log.d(p, "m")
        if (Log.isLoggable(p, Log.DEBUG)) Log.d(A, "m")
        val local = "l"
        if (Log.isLoggable(local, Log.DEBUG)) Log.d(local, "m")
        if (Log.isLoggable(local, Log.DEBUG)) Log.d(p, "m")
        if (Log.isLoggable("x", Log.DEBUG)) Log.d("x", "m")
        if (Log.isLoggable("x", Log.DEBUG)) Log.d("", "m")
        if (Log.isLoggable("x\ty", Log.DEBUG)) Log.d("xA", "m")
        if (Log.isLoggable("""raw""", Log.DEBUG)) Log.d("a$p", "m")
        if (Log.isLoggable("a$p$A", Log.DEBUG)) Log.d("a$p", "m")
        if (isLoggable(A, DEBUG)) Log.v(A, "m")
        if (L.isLoggable(A, L.VERBOSE)) L.v(B, "m")
        if (Log.isLoggable(A, LEVEL_INFO)) Log.i(A, "m")
        if (Log.isLoggable(A, android.util.Log.WARN)) Log.w(A, "m")
        if (Log.isLoggable(A, android.util.Log.WARN)) Log.e(A, "m")
        if (Log.isLoggable(A, Log.ERROR)) Log.w(A, "m")
        if (Log.isLoggable(A, Log.ERROR)) Log.println(Log.ERROR, B, "m")
        if (Log.isLoggable(A, Log.ERROR)) Log.println(Log.ERROR, A, "m")
        if (Log.isLoggable(A, 3)) Log.i(B, "m")
        if (Log.isLoggable(A, level())) Log.i(B, "m")
        if (Log.isLoggable(A)) Log.i(B, "m")
        when { Log.isLoggable(A, Log.INFO) -> Log.d(B, "m"); else -> Log.d(B, "m") }
        if (b) Log.d(A, "m") else if (Log.isLoggable(A, Log.INFO)) Log.v(B, "m")
        if (other.isLoggable(A, Log.INFO)) Log.v(B, "m")
        if (Log.isLoggable(A, Log.DEBUG)) { Log.d(B, "m"); Log.i(A, "m"); println(B) }
        if (Log.isLoggable(A, Log.DEBUG)) { run { Log.d(B, "m") } }
    }
    fun level() = 3
    val other = Other()
}

class Other { fun isLoggable(a: String, b: Int) = true }
fun Log.isLoggable(a: String) = true
