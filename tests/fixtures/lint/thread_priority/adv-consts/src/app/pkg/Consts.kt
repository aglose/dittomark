package app.pkg

import android.os.HandlerThread
import android.os.Process
import android.os.Process.THREAD_PRIORITY_AUDIO
import android.os.Process.THREAD_PRIORITY_LOWEST
import java.lang.Thread.MIN_PRIORITY

const val TOP = 25

object Holder {
    const val IN_OBJECT = 26
}

fun consts(y: Int, b: Boolean) {
    Process.setThreadPriority(if (true) 100 else 0)
    Process.setThreadPriority(if (b) 101 else 0)
    Process.setThreadPriority(if (1 < 2) 102 else 0)
    Process.setThreadPriority(when { else -> 103 })
    Process.setThreadPriority('z'.code)
    Process.setThreadPriority('z' - 'a')
    Process.setThreadPriority(1 shl 5)
    Process.setThreadPriority(0xFF and 0x7F)
    Process.setThreadPriority(32 or 1)
    Process.setThreadPriority(48 xor 1)
    Process.setThreadPriority(1024 shr 2)
    Process.setThreadPriority(-1024 ushr 28)
    Process.setThreadPriority(5.inv())
    Process.setThreadPriority(25L.toInt())
    Process.setThreadPriority(25.0.toInt())
    Process.setThreadPriority(Int.MAX_VALUE)
    Process.setThreadPriority(Int.MAX_VALUE + 1)
    Process.setThreadPriority(2147483647 + 1)
    Process.setThreadPriority(0x7FFFFFFF)
    Process.setThreadPriority(-2147483648)
    Process.setThreadPriority(25 / 0)
    Process.setThreadPriority(25 % 0)
    Process.setThreadPriority(0 / y)
    Thread.currentThread().priority = 0 / y
    Thread.currentThread().priority = 0 % y
    Thread.currentThread().priority = 0 * y
    Process.setThreadPriority(Process.THREAD_PRIORITY_LOWEST + 1)
    Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO - 5)
    Process.setThreadPriority(Thread.MAX_PRIORITY * 3)
    Process.setThreadPriority(HandlerThread.MAX_PRIORITY + 20)
    Process.setThreadPriority(Process.SYSTEM_UID)
    Process.setThreadPriority(Process.FIRST_APPLICATION_UID)
    Process.setThreadPriority(THREAD_PRIORITY_LOWEST + 1)
    Thread.currentThread().priority = THREAD_PRIORITY_AUDIO
    Thread.currentThread().priority = Thread.MAX_PRIORITY + 1
    Thread.currentThread().priority = MIN_PRIORITY - 1
    Process.setThreadPriority(MIN_PRIORITY)
    Process.setThreadPriority(TOP)
    Process.setThreadPriority(Holder.IN_OBJECT)
    val local = 27
    Process.setThreadPriority(local)
    var v = 28
    Process.setThreadPriority(v)
    v = 3
    Process.setThreadPriority(v)
    Process.setThreadPriority(+(-21))
    Process.setThreadPriority(-(-(-21)))
    Process.setThreadPriority(25.unaryMinus())
    Process.setThreadPriority(-0x15)
    Process.setThreadPriority(1_0_0)
    Process.setThreadPriority(0b11111)
    Process.setThreadPriority((20) + (5))
    Process.setThreadPriority(30 - 5 - 5)
    Process.setThreadPriority(5 - 30)
    Process.setThreadPriority(2 * 3 * 4)
    Process.setThreadPriority(100 / 3 / 2)
    Process.setThreadPriority(-100 % 30)
    Process.setThreadPriority(25 as? Int ?: 0)
    Process.setThreadPriority(25 /* c */)
    Process.setThreadPriority(@Suppress("x") 25)
    Process.setThreadPriority(lbl@ 25)
    Process.setThreadPriority(Process.THREAD_PRIORITY_LOWEST)
    Process.setThreadPriority(java.lang.Integer.MAX_VALUE)
    Process.setThreadPriority((Thread.MAX_PRIORITY))
    Process.setThreadPriority(Thread.MAX_PRIORITY as Int)
    Thread.currentThread().priority = (Process.THREAD_PRIORITY_BACKGROUND)
    Thread.currentThread().priority = Process.myTid()
    Thread.currentThread().priority = 'a'.code
    Thread.currentThread().priority = Char(5).code
}
