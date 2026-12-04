package app.pkg

import android.app.Notification

class NotService {
    fun startForeground(id: Int, n: Notification) {}

    fun f(n: Notification) {
        startForeground(0, n)
    }
}
