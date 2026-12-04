package app.pkg

import android.app.Notification

abstract class Fq : android.app.Service() {
    fun f(n: Notification) {
        startForeground(0, n)
        startForeground(1_0 - 10, n)
        startForeground(0x1_0 - 0b1_0000, n)
        startForeground(0X0, n)
        startForeground(0B0, n)
    }
}
