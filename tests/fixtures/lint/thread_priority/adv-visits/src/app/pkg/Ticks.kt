package app.pkg

import android.os.HandlerThread
import android.os.Process

fun ticks() {
    Process.`setThreadPriority`(60)
    `Process`.setThreadPriority(61)
    android.os.`Process`.setThreadPriority(62)
    `Thread`.currentThread().setPriority(63)
    Thread.currentThread().`priority` = 64
    Thread.`currentThread`().priority = 65
    `HandlerThread`("x", 66)
    val a = HandlerThread.`MAX_PRIORITY`
    val b = `HandlerThread`.MIN_PRIORITY
    Process.setThreadPriority(Thread.`MAX_PRIORITY`)
    Thread.currentThread().priority = Process.`THREAD_PRIORITY_AUDIO`
}

class `My HT` : HandlerThread("x") {
    val c = MAX_PRIORITY
}
