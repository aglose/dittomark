package app.pkg

import android.app.Notification
import android.app.Service
import android.content.Intent
import android.os.IBinder
import androidx.core.app.ServiceCompat

class S : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    fun a(n: Notification) {
        startForeground(0, n)
        startForeground(1, n)
        startForeground((0), n)
        this.startForeground(0, n)
        super.startForeground(0, n)
        startForeground(0x0, n)
        startForeground(0b0, n)
        startForeground(0_0, n)
        startForeground(00, n)
        startForeground(1 - 1, n)
        startForeground(2 * 0, n)
        startForeground(-0, n)
        startForeground(+0, n)
        startForeground(0, n, 0)
        startForeground(id = 0, notification = n)
        startForeground(notification = n, id = 0)
        startForeground(0 / 1, n)
        startForeground(0 % 2, n)
        startForeground(1 / 2, n)
        startForeground(0 + 0, n)
        startForeground(1 + -1, n)
        startForeground(2147483647 + 1 + 2147483647 + 1, n)
        startForeground(-2147483647 - 1 - -2147483647 - 1, n)
        startForeground(65536 * 65536, n)
        startForeground(2, n)
        startForeground(0 - 1, n)
        startForeground(
            0,
            n,
        )
        fun local() {
            startForeground(0, n)
        }
        ServiceCompat.startForeground(this, 0, n, 0)
    }

    val p: Unit
        get() = startForeground(0, Notification())

    init {
        startForeground(0, Notification())
    }
}

object O : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
    fun f(n: Notification) = startForeground(0, n)
}

fun Service.ext(n: Notification) {
    startForeground(0, n)
}

fun android.app.Service.ext2(n: Notification) {
    startForeground(0, n)
}
