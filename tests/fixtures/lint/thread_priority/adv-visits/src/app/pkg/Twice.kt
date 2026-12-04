package app.pkg

import android.os.HandlerThread
import android.os.Process

class DefaultVal(val a: Int = run { Process.setThreadPriority(25); 0 })

class DefaultVar(var a: Int = run { Process.setThreadPriority(26); 0 }, b: Int = 1)

class DefaultPlain(a: Int = run { Process.setThreadPriority(27); 0 })

class Twin(a: Int = 0) : HandlerThread("x", 31) {
    init {
        Process.setThreadPriority(28)
    }
}

class NoTwin(a: Int) : HandlerThread("x", 32) {
    init {
        Process.setThreadPriority(29)
    }
}

class TwinArgs(a: Int = 0) : HandlerThread("x", run { Process.setThreadPriority(33); 0 })

val lit = object : HandlerThread("x", 34) {}

val lit2 = object : HandlerThread("x", run { Process.setThreadPriority(35); 0 }) {}

val ref = object : HandlerThread("x", HandlerThread.MAX_PRIORITY) {}

class TwinRef(a: Int = HandlerThread.MIN_PRIORITY) : HandlerThread("x", HandlerThread.NORM_PRIORITY) {
    init {
        val x = HandlerThread.MAX_PRIORITY
    }
}

class PrivTwin private constructor(a: Int = 0) : HandlerThread("x", 36)

enum class En(val p: Int = run { Process.setThreadPriority(37); 0 }) {
    A, B(run { Process.setThreadPriority(38); 1 });
    init {
        Process.setThreadPriority(39)
    }
}

fun assign() {
    Thread.currentThread().priority = run { Process.setThreadPriority(40); 5 }
    Thread.currentThread().name = run { Process.setThreadPriority(41); "n" }
    Thread.currentThread().priority += 20
}
