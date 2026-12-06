package test.pkg

import android.app.Notification
import android.app.NotificationManager
import androidx.annotation.RequiresPermission

fun postUnchecked(nm: NotificationManager, n: Notification) {
    nm.notify(1, n)
}

fun postIfChecked(nm: NotificationManager, n: Notification) {
    if (nm.areNotificationsEnabled()) {
        nm.notify(2, n)
    }
}

fun postEarlyReturn(nm: NotificationManager, n: Notification) {
    if (!nm.areNotificationsEnabled()) return
    nm.notify(3, n)
}

@RequiresPermission("android.permission.POST_NOTIFICATIONS")
fun postAnnotated(nm: NotificationManager, n: Notification) {
    nm.notify(4, n)
}
