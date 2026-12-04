package app.pkg

import android.os.HandlerThread
import android.os.Process
import android.os.Process.setThreadPriority

class Member {
    fun setThreadPriority(p: Int) {}
    fun g() {
        setThreadPriority(50)
    }
}

fun localFun() {
    fun setThreadPriority(p: Int) {}
    setThreadPriority(51)
}

fun topImported() {
    setThreadPriority(52)
}

class Outer {
    class HandlerThread(val n: String, val p: Int)
    fun g() = HandlerThread("x", 53)
}

class Th : Thread() {
    fun g() {
        var priority = 0
        priority = 54
        fun setPriority(p: Int) {}
        setPriority(55)
    }
    fun h() {
        priority = 56
    }
}

class Th2 : Thread() {
    val other = object {
        var priority = 0
        fun g() {
            priority = 57
        }
    }
}

class LocalProcess {
    object Process {
        fun setThreadPriority(p: Int) {}
    }
    fun g() = Process.setThreadPriority(58)
}
