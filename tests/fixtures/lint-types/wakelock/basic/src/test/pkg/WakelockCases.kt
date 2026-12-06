package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.os.PowerManager

class WakelockActivity(private val pm: PowerManager) : Activity() {
    private var fieldLock: PowerManager.WakeLock? = null

    fun acquireWithTimeout() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:tag")
        lock.acquire(10_000L)
        lock.release()
    }

    fun badFlags() {
        val lock = pm.newWakeLock(
            PowerManager.PARTIAL_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP,
            "app:badflags"
        )
        lock.acquire(1000L)
        lock.release()
    }

    fun goodFlags() {
        @Suppress("DEPRECATION")
        val lock = pm.newWakeLock(
            PowerManager.SCREEN_DIM_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP,
            "app:okflags"
        )
        lock.acquire(1000L)
        lock.release()
    }

    fun badEarlyReturn(cond: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:early")
        lock.acquire()
        if (cond) {
            return
        }
        lock.release()
    }

    fun badThrowingCall() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:exc")
        lock.acquire()
        riskyWork()
        lock.release()
    }

    fun goodTryFinally() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:safe")
        lock.acquire()
        try {
            riskyWork()
        } finally {
            lock.release()
        }
    }

    fun goodIsHeldGuard() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:held")
        lock.acquire()
        try {
            riskyWork()
        } finally {
            if (lock.isHeld) {
                lock.release()
            }
        }
    }

    fun goodNullGuard() {
        val lock: PowerManager.WakeLock? = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:null")
        lock?.acquire()
        try {
            riskyWork()
        } finally {
            if (lock != null) {
                lock.release()
            }
        }
    }

    fun fieldAcquireNotFlowChecked() {
        val l = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:field")
        fieldLock = l
        fieldLock?.acquire()
        riskyWork()
        fieldLock?.release()
    }

    override fun onPause() {
        super.onPause()
        fieldLock?.release()
    }

    override fun onDestroy() {
        super.onDestroy()
        fieldLock?.release()
    }

    @SuppressLint("WakelockTimeout", "Wakelock")
    fun suppressed() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP, "app:sup")
        lock.acquire()
        riskyWork()
        lock.release()
    }

    private fun riskyWork() {
        throw RuntimeException("boom")
    }
}

class NotAnActivity {
    private var lock: PowerManager.WakeLock? = null

    fun onDestroy() {
        lock?.release()
    }
}
