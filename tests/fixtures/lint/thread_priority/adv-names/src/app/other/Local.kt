package app.other

import android.os.Process

class Thread(val x: Int) {
    var priority = 0
}

fun localThread() {
    Thread(1).priority = 40
    Thread(1).setPriority(41)
    Process.setThreadPriority(42)
}

fun Thread.setPriority(p: Int) {}
