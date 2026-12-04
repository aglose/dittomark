@file:RequiresApi(19)

package app.pkg

import androidx.annotation.RequiresApi
import android.service.notification.StatusBarNotification
import app.pkg.base.*

class Sub : Base()

class Sub2 : Base() {
    override fun onNotificationRemoved(sbn: StatusBarNotification?) {}
}
