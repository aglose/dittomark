package app.pkg

import android.os.HandlerThread
import android.os.Process

class SuperCall : HandlerThread("x", 30)
class SuperCall2 : HandlerThread("x", Thread.MIN_PRIORITY)

class NotThread {
    var priority = 0
    fun setPriority(p: Int) {}
    fun g() {
        priority = 11
        setPriority(12)
        this.priority = 13
    }
}

class InThread : Thread() {
    fun g() {
        Process.setThreadPriority(MAX_PRIORITY)
    }
}

fun Thread.ext() {
    priority = 15
}

fun String.ext2() {
    priority = 16
}
var priority = 0

fun ok() {
    Process.setThreadPriority(-20)
    Process.setThreadPriority(19)
    Thread.currentThread().setPriority(1)
    Thread.currentThread().setPriority(10)
    Thread.currentThread().setPriority(25L)
    HandlerThread("n", 0)
}
