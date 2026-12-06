package test.pkg

import android.annotation.SuppressLint
import android.os.PowerManager

class SuppressedFirst(private val pm: PowerManager) {
    @SuppressLint("Wakelock")
    fun firstSuppressed() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:one")
        lock.acquire()
    }

    fun secondUnsuppressed() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:two")
        lock.acquire()
    }
}
