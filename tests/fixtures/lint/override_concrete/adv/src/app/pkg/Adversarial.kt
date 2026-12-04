package app.pkg

import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import androidx.annotation.RequiresApi

fun localFunction() {
    @RequiresApi(21)
    fun local() {
        val x = object : NotificationListenerService() {}
    }
}

fun parameter(@RequiresApi(21) l: Any = object : NotificationListenerService() {}) {}

fun annotatedExpression() {
    val y = @RequiresApi(21) object : NotificationListenerService() {}
}

fun anonymousFunction() {
    val f = @RequiresApi(21) fun() {
        val z = object : NotificationListenerService() {}
    }
}

class Lexical {
    open class NotificationListenerService
    class NotAService : NotificationListenerService()
}

fun localShadow() {
    open class NotificationListenerService
    val w = object : NotificationListenerService() {}
}

class Extension : NotificationListenerService() {
    fun StatusBarNotification.onNotificationPosted() {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class Vararg : NotificationListenerService() {
    fun onNotificationPosted(vararg sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class Lambda : NotificationListenerService() {
    val onNotificationPosted = { sbn: StatusBarNotification -> }
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class InCompanion : NotificationListenerService() {
    companion object {
        fun onNotificationPosted(sbn: StatusBarNotification) {}
    }
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class Context2 : NotificationListenerService() {
    context(s: String)
    fun onNotificationPosted(sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class Suspending : NotificationListenerService() {
    suspend fun onNotificationPosted(sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class Internal : NotificationListenerService() {
    internal fun onNotificationPosted(sbn: StatusBarNotification, x: Int = 0) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

annotation class Other

fun controls(@Other l: Any = object : NotificationListenerService() {}) {
    @Other
    fun local() {
        val x = object : NotificationListenerService() {}
    }
    val y = @Other object : NotificationListenerService() {}
    val z = @[Other RequiresApi(21)] object : NotificationListenerService() {}
    val r = @RequiresApi(21) run { object : NotificationListenerService() {} }
}

class Renamed : NotificationListenerService() {
    @JvmName("posted")
    fun onNotificationPosted(sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class InternalExact : NotificationListenerService() {
    internal fun onNotificationPosted(sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}
