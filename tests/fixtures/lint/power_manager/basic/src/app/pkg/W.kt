package app.pkg

import android.content.Context
import android.os.PowerManager
import android.os.PowerManager.PARTIAL_WAKE_LOCK

const val GOOD = "app:tag"
const val BAD = "tag"
val NONCONST = "x"
const val EMPTY = ""

class W(private val pm: PowerManager, context: Context) {
    companion object {
        const val TAG = "companion"
    }

    fun f(p: PowerManager?, other: Any) {
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "*alarm*")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "*alarm")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "*")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "**")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "mytag")
        pm.newWakeLock(PARTIAL_WAKE_LOCK, "app:mytag")
        p?.newWakeLock(1, "a" + "b")
        p!!.newWakeLock(1, "a" + ":b")
        pm.newWakeLock(1, GOOD)
        pm.newWakeLock(1, BAD)
        pm.newWakeLock(1, NONCONST)
        pm.newWakeLock(1, EMPTY)
        pm.newWakeLock(1, TAG)
        pm.newWakeLock(1, "$BAD")
        pm.newWakeLock(1, "${BAD}x")
        pm.newWakeLock(1, "$BAD:x")
        pm.newWakeLock(1, """raw""")
        pm.newWakeLock(1, "escA")
        pm.newWakeLock(1, "tab\t")
        val local = "loc"
        pm.newWakeLock(1, local)
        pm.newWakeLock(1, javaClass.simpleName)
        (other as PowerManager).newWakeLock(1, "cast")
        val wl = pm.newWakeLock(
            1,
            "multi"
        )
        pm.newWakeLock(1)
        pm.newWakeLock(1, "a:b", 3)
    }

    fun g(context: Context) {
        (context.getSystemService(Context.POWER_SERVICE) as PowerManager).newWakeLock(1, "svc")
        context.getSystemService(PowerManager::class.java).newWakeLock(1, "cls")
    }
}

class Fake {
    fun newWakeLock(a: Int, b: String) {}
    fun x() {
        newWakeLock(1, "fake")
        this.newWakeLock(1, "fake")
    }
}
