package androidx.core.app

import android.app.PendingIntent
import android.content.Context

class NotificationCompat {
    open class Builder(context: Context, channelId: String) {
        open fun setContentIntent(intent: PendingIntent?): Builder = this
        open fun setFullScreenIntent(intent: PendingIntent?, highPriority: Boolean): Builder = this
        open fun addAction(icon: Int, title: CharSequence?, intent: PendingIntent?): Builder = this
    }
}
