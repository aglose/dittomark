package app.pkg

import android.os.Process

val TOPVAL = 30
private val PTOPVAL = 31
const val TOPC = 32
var TOPVAR = 33

object O {
    val OV = 34
    const val OC = 35
}

class C(val ctorVal: Int = 36) {
    val member = 37
    companion object {
        const val CC = 38
        val CV = 39
    }
    fun g() {
        Process.setThreadPriority(member)
        Process.setThreadPriority(CC)
        Process.setThreadPriority(CV)
        Process.setThreadPriority(ctorVal)
        Process.setThreadPriority(this.member)
    }
}

fun fields(b: Boolean, y: Int) {
    Process.setThreadPriority(+21)
    Process.setThreadPriority(+(21))
    Process.setThreadPriority(+(-21))
    Process.setThreadPriority(-(+21))
    Process.setThreadPriority(+-21)
    Process.setThreadPriority(- -21)
    Process.setThreadPriority(TOPVAL)
    Process.setThreadPriority(PTOPVAL)
    Process.setThreadPriority(TOPC)
    Process.setThreadPriority(TOPVAR)
    Process.setThreadPriority(O.OV)
    Process.setThreadPriority(O.OC)
    Process.setThreadPriority(C.CC)
    Process.setThreadPriority(C.CV)
    val a = 40
    if (a > 0) {
        Process.setThreadPriority(a)
    }
    if (b) {
        Process.setThreadPriority(a)
    }
    var v = 41
    if (b) v = 2
    Process.setThreadPriority(v)
    var w = 42
    Process.setThreadPriority(w)
    w++
    val la = 43
    run { Process.setThreadPriority(la) }
    val chain = a + 3
    Process.setThreadPriority(chain)
    val notConst = y
    Process.setThreadPriority(notConst)
    Process.setThreadPriority(if (false) 0 else 44)
    Process.setThreadPriority(if (true) 45 else y)
    Process.setThreadPriority(if (!false) 46 else 0)
    Process.setThreadPriority(if (true && b) 47 else 0)
    Process.setThreadPriority(if (false || true) 48 else 0)
    Process.setThreadPriority(if (1 == 1) 49 else 0)
    Process.setThreadPriority(if (true) { 50 } else { 0 })
    Process.setThreadPriority(if (true) { y; 51 } else { 0 })
    Process.setThreadPriority(25.plus(1))
    Process.setThreadPriority(25.times(2))
    Process.setThreadPriority(30.coerceAtMost(40))
    Process.setThreadPriority(25.toShort().toInt())
    Process.setThreadPriority(300.toByte().toInt())
    Process.setThreadPriority(25.5.toInt())
    Process.setThreadPriority((25.9f).toInt())
    Process.setThreadPriority((25 + 0.5).toInt())
    Process.setThreadPriority(25.unaryPlus())
    Process.setThreadPriority(5.inv() * 5)
    Process.setThreadPriority(1.shl(6))
    Process.setThreadPriority(Long.MAX_VALUE.toInt())
    Process.setThreadPriority(Short.MAX_VALUE.toInt())
    Process.setThreadPriority(Integer.MIN_VALUE)
    Process.setThreadPriority(kotlin.Int.MAX_VALUE)
    Process.setThreadPriority(25 + 'a'.code)
    Process.setThreadPriority('a'.code - 70)
    Process.setThreadPriority(('a' + 1).code)
    Process.setThreadPriority('\n'.code + 20)
    Process.setThreadPriority('A'.code)
    Process.setThreadPriority(java.lang.Thread.MAX_PRIORITY + 20)
    Process.setThreadPriority((Thread.MAX_PRIORITY) + 20)
    Process.setThreadPriority(25.compareTo(3) + 30)
    Process.setThreadPriority(when (1) { else -> 52 })
    Process.setThreadPriority(try { 53 } finally { })
    Process.setThreadPriority(53 ?: 0)
    Process.setThreadPriority(54!!)
    Process.setThreadPriority("55".length)
    Process.setThreadPriority(intArrayOf(1, 2).size + 30)
    Process.setThreadPriority(-2147483648 - 1)
    Process.setThreadPriority(-0x80000000)
    Process.setThreadPriority(25 shl 32)
    Process.setThreadPriority(56 and y)
    Process.setThreadPriority(0 and y)
    Process.setThreadPriority(0 * 5)
}
