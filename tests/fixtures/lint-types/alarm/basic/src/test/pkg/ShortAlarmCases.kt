package test.pkg

import android.app.AlarmManager
import android.app.PendingIntent

fun alarms(am: AlarmManager, pi: PendingIntent) {
    am.setRepeating(AlarmManager.ELAPSED_REALTIME, 1000L, 60000L, pi)
    am.setRepeating(AlarmManager.ELAPSED_REALTIME, 5000L, 10000L, pi)
    am.setRepeating(AlarmManager.ELAPSED_REALTIME, 1000L, 10000L, pi)
    am.setRepeating(AlarmManager.ELAPSED_REALTIME, 5000L, 60000L, pi)
}
