package app.pkg

import android.os.HandlerThread.MAX_PRIORITY
import android.os.Process

fun f2() {
    Process.setThreadPriority(MAX_PRIORITY)
    val a = MAX_PRIORITY
    Process.setThreadPriority(0x19)
    Process.setThreadPriority(1_000)
    Thread.currentThread().setPriority(-1)
    Process.setThreadPriority(priority = 25)
    Process.setThreadPriority(5 * 5)
    Process.setThreadPriority(-(21))
}

class T3 : Thread() {
    init {
        priority = 11
        setPriority(Process.THREAD_PRIORITY_BACKGROUND)
        this.priority = 14
    }
}
