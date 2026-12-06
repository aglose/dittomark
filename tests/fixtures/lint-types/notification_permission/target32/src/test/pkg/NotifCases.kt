package test.pkg

import android.app.Notification
import android.app.NotificationManager

fun post(nm: NotificationManager, n: Notification) {
    nm.notify(1, n)
}
