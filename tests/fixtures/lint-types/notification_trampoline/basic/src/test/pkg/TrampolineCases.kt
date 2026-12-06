package test.pkg

import android.app.Activity
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.IBinder
import androidx.core.app.NotificationCompat

class TargetActivity : Activity()

class SafeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        // Does not launch an activity
    }
}

class SafeService : Service() {
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null
}

class TrampolineCases(private val ctx: Context) {
    fun badImplicitBroadcastContentIntent() {
        val intent = Intent("test.pkg.SOME_ACTION")
        val pi = PendingIntent.getBroadcast(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").setContentIntent(pi)
    }

    fun badImplicitServiceFullScreenIntent() {
        val intent = Intent("test.pkg.SOME_SERVICE")
        val pi = PendingIntent.getService(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").setFullScreenIntent(pi, false)
    }

    fun badDirectPendingIntent() {
        NotificationCompat.Builder(ctx, "ch").setContentIntent(
            PendingIntent.getBroadcast(ctx, 0, Intent("test.pkg.DIRECT"), PendingIntent.FLAG_IMMUTABLE)
        )
    }

    fun badSafeReceiver() {
        val intent = Intent(ctx, SafeReceiver::class.java)
        val pi = PendingIntent.getBroadcast(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").setContentIntent(pi)
    }

    fun badSafeService() {
        val intent = Intent(ctx, SafeService::class.java)
        val pi = PendingIntent.getService(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").setContentIntent(pi)
    }

    fun goodActivityPendingIntent() {
        val intent = Intent(ctx, TargetActivity::class.java)
        val pi = PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").setContentIntent(pi)
    }

    fun goodAddActionBroadcast() {
        val intent = Intent("test.pkg.SOME_ACTION")
        val pi = PendingIntent.getBroadcast(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").addAction(0, "Action", pi)
    }

    fun goodAddActionService() {
        val intent = Intent(ctx, SafeService::class.java)
        val pi = PendingIntent.getService(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        NotificationCompat.Builder(ctx, "ch").addAction(0, "Action", pi)
    }
}
