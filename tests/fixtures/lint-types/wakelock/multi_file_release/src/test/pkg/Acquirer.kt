package test.pkg

import android.os.PowerManager

class Acquirer(private val pm: PowerManager) {
    var lock: PowerManager.WakeLock? = null

    fun start() {
        lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:multi")
        lock?.acquire()
    }
}
