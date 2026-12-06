package test.pkg

import android.os.PowerManager

class NoRelease(private val pm: PowerManager) {
    fun firstAcquire() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:one")
        lock.acquire()
    }

    fun secondAcquire() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:two")
        lock.acquire()
    }
}
