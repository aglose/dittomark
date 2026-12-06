package test.pkg

import android.app.Activity
import android.os.PowerManager

const val TOP_BAD_FLAGS = PowerManager.PARTIAL_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP

open class BaseActivity : Activity()

class SubActivity(private val pm: PowerManager) : BaseActivity() {
    companion object {
        const val COMP_BAD_FLAGS = PowerManager.PARTIAL_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP
    }

    private var fieldLock: PowerManager.WakeLock? = null

    fun goodIsHeldMethodCall() {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:heldcall")
        lock.acquire()
        try {
            risky()
        } finally {
            if (lock.isHeld()) {
                lock.release()
            }
        }
    }

    fun badSingleStmtIf(cond: Boolean) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:singleif")
        lock.acquire()
        if (cond) return
        lock.release()
    }

    fun badWhenReturn(x: Int) {
        val lock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "app:when")
        lock.acquire()
        when (x) {
            1 -> return
            else -> {}
        }
        lock.release()
    }

    fun badConstFlags() {
        val localFlags = PowerManager.PARTIAL_WAKE_LOCK or PowerManager.ACQUIRE_CAUSES_WAKEUP
        val l1 = pm.newWakeLock(localFlags, "app:local")
        l1.acquire(1000L)
        val l2 = pm.newWakeLock(TOP_BAD_FLAGS, "app:top")
        l2.acquire(1000L)
        val l3 = pm.newWakeLock(COMP_BAD_FLAGS, "app:comp")
        l3.acquire(1000L)
    }

    fun qualifiedFieldLock() {
        this.fieldLock?.acquire()
        risky()
        this.fieldLock?.release()
    }

    override fun onDestroy() {
        super.onDestroy()
        this.fieldLock?.release()
    }

    private fun risky() {
        throw RuntimeException("err")
    }
}
