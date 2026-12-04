package app.pkg

import android.os.HandlerThread
import android.os.Process

const val C = 25

fun f(tid: Int, t: Thread) {
    Process.setThreadPriority(Thread.MAX_PRIORITY)
    Process.setThreadPriority(25)
    Process.setThreadPriority(-21)
    Process.setThreadPriority(-20)
    Process.setThreadPriority(19)
    Process.setThreadPriority(tid, Thread.MIN_PRIORITY)
    Process.setThreadPriority(tid, 20)
    Process.setThreadPriority(Process.THREAD_PRIORITY_BACKGROUND)
    Process.setThreadPriority(HandlerThread.MAX_PRIORITY)
    Process.setThreadPriority((25))
    Process.setThreadPriority(25 as Int)
    Process.setThreadPriority(20 + 5)
    Process.setThreadPriority(java.lang.Thread.NORM_PRIORITY)
    android.os.Process.setThreadPriority(30)
    HandlerThread("n", Thread.MAX_PRIORITY)
    HandlerThread("n", 30)
    HandlerThread("n", HandlerThread.MIN_PRIORITY)
    HandlerThread("n")
    android.os.HandlerThread("n", 30)
    val x = HandlerThread.NORM_PRIORITY
    val y = android.os.HandlerThread.NORM_PRIORITY
    val z = Thread.NORM_PRIORITY
    Thread.currentThread().setPriority(Process.THREAD_PRIORITY_BACKGROUND)
    Thread.currentThread().setPriority(11)
    Thread.currentThread().setPriority(0)
    Thread.currentThread().setPriority(5)
    Thread.currentThread().priority = 11
    Thread().setPriority(12)
    HandlerThread("x").setPriority(12)
}

class MyHT : HandlerThread("x") {
    fun g() {
        Process.setThreadPriority(MAX_PRIORITY)
        setPriority(13)
    }
}
