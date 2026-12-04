package app.pkg

import android.os.HandlerThread
import android.os.Process

fun params(p: Int = 30, b: Boolean = true, q: Int = 0) {
    if (b) Process.setThreadPriority(p)
    if (p > 0) Process.setThreadPriority(p)
    Process.setThreadPriority(p.toInt())
    Thread.currentThread().priority = q
    HandlerThread("n", p)
    val l = { x: Int -> Process.setThreadPriority(x) }
    fun nested(r: Int = 31) = Process.setThreadPriority(r)
    val outer = 32
    fun nested2() = Process.setThreadPriority(outer)
    val typed: Int = 33
    Process.setThreadPriority(typed)
    val viaIf = if (b) 34 else 35
    Process.setThreadPriority(viaIf)
}

fun exprBody(p: Int = 36) = Process.setThreadPriority(p)

class Ctor(val a: Int) {
    constructor(x: Int = 37, y: String) : this(x) {
        Process.setThreadPriority(x)
    }
}

fun Thread.daemonize() {
    isDaemon = run { Process.setThreadPriority(38); true }
}
