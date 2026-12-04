package app.pkg.base

import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

open class Base : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification?) {}
}
