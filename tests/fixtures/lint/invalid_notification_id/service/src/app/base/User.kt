package app.base

import android.app.Notification

class User : Service() {
    fun f(n: Notification) {
        startForeground(0, n)
    }
}

fun Service.ext(n: Notification) {
    startForeground(0, n)
}
