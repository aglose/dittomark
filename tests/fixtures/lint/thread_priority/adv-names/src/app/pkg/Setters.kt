package app.pkg

import android.os.Process

val TOPZ = 0
const val CTOP0 = 0

fun s1(q: Int = 0, r: Int = 12) {
    val z = 0
    Thread.currentThread().priority = z
    Thread.currentThread().priority = q
    Thread.currentThread().priority = TOPZ
    Thread.currentThread().priority = CTOP0
    Thread.currentThread().setPriority(q)
    Thread.currentThread().setPriority(z)
    Thread.currentThread().priority = (z)
    Thread.currentThread().priority = r
}

fun Thread.s2() {
    name = run { Process.setThreadPriority(50); "n" }
    priority = run { Process.setThreadPriority(51); 5 }
    isDaemon = run { Process.setThreadPriority(52); true }
}

fun s3() {
    Thread.currentThread().isDaemon = run { Process.setThreadPriority(53); true }
    Thread.currentThread().contextClassLoader = run { Process.setThreadPriority(54); null }
}

class S4 : Thread() {
    fun g() {
        priority = run { Process.setThreadPriority(55); 5 }
        this.priority = run { Process.setThreadPriority(56); 5 }
    }
}
