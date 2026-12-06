package test.pkg

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.PendingIntent

fun schedule(am: AlarmManager, pi: PendingIntent) {
    am.setExact(AlarmManager.RTC_WAKEUP, 10_000L, pi)
    try {
        am.setExact(AlarmManager.RTC_WAKEUP, 20_000L, pi)
    } catch (_: SecurityException) {
    }
}

@SuppressLint("ScheduleExactAlarm")
fun suppressed(am: AlarmManager, pi: PendingIntent) {
    am.setExact(AlarmManager.RTC_WAKEUP, 30_000L, pi)
}
