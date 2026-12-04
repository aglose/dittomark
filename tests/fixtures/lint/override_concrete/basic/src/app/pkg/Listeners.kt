package app.pkg

import android.annotation.TargetApi
import android.os.Build
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import androidx.annotation.RequiresApi

class Neither : NotificationListenerService()

class Both : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification?) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification?) {}
}

class OnlyPosted : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification) {}
}

class OnlyRemoved : NotificationListenerService() {
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}

class WrongSignature : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification, rankingMap: RankingMap) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification, rankingMap: RankingMap) {}
}

abstract class AbstractBase : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification) {}
}

class FromBase : AbstractBase() {
    override fun onNotificationRemoved(sbn: android.service.notification.StatusBarNotification) {}
}

class FromBaseMissing : AbstractBase()

@RequiresApi(21)
class Annotated : NotificationListenerService()

@RequiresApi(api = 19)
class Annotated19 : NotificationListenerService()

@TargetApi(20)
class Target20 : NotificationListenerService()

@TargetApi(Build.VERSION_CODES.LOLLIPOP)
class TargetNamed : NotificationListenerService()

@RequiresApi(21)
class Outer {
    class Nested : NotificationListenerService()
}

class Qualified : android.service.notification.NotificationListenerService()

object Obj : NotificationListenerService()

val anon = object : NotificationListenerService() {}

open class AbstractRedeclared : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification) {}
    override fun onNotificationRemoved(sbn: StatusBarNotification) {}
}
class Concrete : AbstractRedeclared()

@RequiresApi(value = 17)
@TargetApi(19)
class TwoAnnotations : NotificationListenerService()

class InFunction {
    @RequiresApi(21)
    fun f() {
        class Local : NotificationListenerService()
    }
}

class SuspendIt : NotificationListenerService() {
    fun StatusBarNotification.onNotificationPosted() {}
    abstract inner class X
}
