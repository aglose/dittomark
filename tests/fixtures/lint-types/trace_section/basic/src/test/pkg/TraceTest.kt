package test.pkg

import android.os.Trace

fun missingEnd() {
    Trace.beginSection("missing")
}

fun earlyReturn(flag: Boolean) {
    Trace.beginSection("early")
    if (flag) return
    Trace.endSection()
}

fun mayThrowExplicit(flag: Boolean) {
    Trace.beginSection("throw")
    if (flag) throw IllegalStateException("boom")
    Trace.endSection()
}

fun mayThrowCall() {
    Trace.beginSection("call")
    System.currentTimeMillis()
    Trace.endSection()
}

fun properlyClosedTryFinally(flag: Boolean): Int {
    Trace.beginSection("ok")
    try {
        if (flag) return 1
        System.currentTimeMillis()
        return 2
    } finally {
        Trace.endSection()
    }
}

fun guardedByIsEnabled() {
    if (Trace.isEnabled()) {
        Trace.beginSection("guarded")
    }
    if (Trace.isEnabled()) {
        Trace.endSection()
    }
}

fun caughtException() {
    Trace.beginSection("caught")
    try {
        System.currentTimeMillis()
    } catch (e: Exception) {
        // handled
    }
    Trace.endSection()
}

suspend fun doSuspendWork() {}

suspend fun callsSuspendInTrace() {
    Trace.beginSection("suspend")
    try {
        doSuspendWork()
    } finally {
        Trace.endSection()
    }
}

fun nestedOk() {
    Trace.beginSection("outer")
    Trace.beginSection("inner")
    Trace.endSection()
    Trace.endSection()
}

fun nestedMissingOne() {
    Trace.beginSection("outer")
    Trace.beginSection("inner")
    Trace.endSection()
}

fun safeCallInBetween(): Int {
    Trace.beginSection("safe")
    val xs = listOf(1, 2, 3)
    val empty = xs.isEmpty()
    Trace.endSection()
    return if (empty) 0 else 1
}
