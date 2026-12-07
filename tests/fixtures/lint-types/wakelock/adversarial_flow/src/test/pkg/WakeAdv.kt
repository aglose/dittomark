package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.os.PowerManager
import android.os.PowerManager.WakeLock as WL
import java.util.concurrent.Semaphore

typealias Lock = PowerManager.WakeLock
typealias Act = Activity

fun PowerManager.WakeLock.acquire(tag: String) {
    acquire(10L)
}

fun Semaphore.release(n: String) {}

class WakeAdv(private val pm: PowerManager, private val sem: Semaphore) {
    private val fieldLock: Lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:f")

    fun simple() {
        val lock: WL = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:1")
        lock.acquire()
        lock.release()
    }

    fun withScope() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:2")
        with(lock) {
            acquire()
            work()
            release()
        }
        lock.run {
            acquire()
            release()
        }
        lock.also { it.acquire() }.let { it.release() }
    }

    fun loops(items: List<Int>) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:3")
        for (i in items) {
            lock.acquire()
            if (i == 2) continue
            lock.release()
        }
        while (true) {
            lock.acquire()
            if (items.isEmpty()) break
            lock.release()
        }
    }

    fun throwPath(flag: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:4")
        lock.acquire()
        if (flag) throw IllegalStateException("x")
        lock.release()
    }

    fun javaThrows() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:5")
        lock.acquire()
        Thread.sleep(10)
        lock.release()
    }

    fun kotlinCall() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:6")
        lock.acquire()
        work()
        println("x")
        lock.release()
    }

    @Throws(Exception::class)
    fun throwsAnn() {}

    fun kotlinThrowsAnn() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:7")
        lock.acquire()
        throwsAnn()
        lock.release()
    }

    fun tryCatch() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:8")
        lock.acquire()
        try {
            Thread.sleep(10)
        } catch (e: InterruptedException) {
            return
        }
        lock.release()
    }

    fun tryFinallyInside() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:9")
        try {
            lock.acquire()
            Thread.sleep(10)
        } finally {
            lock.release()
        }
    }

    fun elvisReturn(s: String?) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:10")
        lock.acquire()
        val t = s ?: return
        println(t)
        lock.release()
    }

    fun safeRelease(lock: PowerManager.WakeLock?) {
        lock?.acquire()
        lock?.release()
        lock?.acquire()
        lock?.let { it.release() }
    }

    fun lambdaReturn(items: List<Int>) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:11")
        lock.acquire()
        items.forEach { if (it == 0) return }
        lock.release()
    }

    fun lambdaLocalReturn(items: List<Int>) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:12")
        lock.acquire()
        items.forEach { if (it == 0) return@forEach }
        lock.release()
    }

    fun otherRelease() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:13")
        lock.acquire()
        sem.release()
        sem.release("x")
    }

    fun extensionAcquire() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:14")
        lock.acquire("tag")
        sem.acquire()
        lock.release()
    }

    fun fieldAcquire(flag: Boolean) {
        fieldLock.acquire()
        if (flag) return
        fieldLock.release()
    }

    fun whenExpr(n: Int) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:15")
        lock.acquire()
        val r = when (n) {
            1 -> return
            else -> 2
        }
        println(r)
        lock.release()
    }

    fun ifElseRelease(flag: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:16")
        lock.acquire()
        if (flag) {
            lock.release()
        } else {
            work()
            lock.release()
        }
    }

    fun twoReleases(flag: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:17")
        lock.acquire()
        if (flag) {
            lock.release()
            return
        }
        Thread.sleep(1)
        lock.release()
    }

    fun nullCheck(lock: PowerManager.WakeLock?) {
        lock!!.acquire()
        Thread.sleep(1)
        if (lock != null) lock.release()
    }

    @SuppressLint("Wakelock")
    fun suppressedFlow(flag: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:18")
        lock.acquire()
        if (flag) return
        lock.release()
    }

    @Suppress("WakelockTimeout")
    fun suppressedTimeout() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:19")
        lock.acquire(5L)
        lock.acquire()
        lock.release()
    }

    fun callableRef() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "a:20")
        val f = lock::acquire
        f()
        lock.release()
    }

    fun flags() {
        val both = PowerManager.PARTIAL_WAKE_LOCK + PowerManager.ACQUIRE_CAUSES_WAKEUP
        pm.newWakeLock(both, "a:21").acquire(1L)
        pm.newWakeLock(PowerManager.SCREEN_DIM_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP, "a:22").acquire(1L)
        pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK.or(PowerManager.ACQUIRE_CAUSES_WAKEUP), "a:23").acquire(1L)
        pm.newWakeLock(0x1000_0001, "a:24").acquire(1L)
    }

    private fun work() {}
}

class LockActivity : Act() {
    private var lock: PowerManager.WakeLock? = null
    override fun onDestroy() {
        super.onDestroy()
        lock?.release()
        lock?.let { it.release() }
    }

    inner class Helper {
        fun onDestroy() {
            lock?.release()
        }
    }

    companion object {
        fun onDestroy(l: PowerManager.WakeLock) {
            l.release()
        }
    }
}

class NotActivity {
    fun onDestroy(l: PowerManager.WakeLock) {
        l.release()
    }
}
