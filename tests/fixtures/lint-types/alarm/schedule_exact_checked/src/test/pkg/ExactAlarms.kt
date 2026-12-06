package test.pkg

import android.app.AlarmManager
import android.app.PendingIntent

fun schedule(am: AlarmManager, pi: PendingIntent) {
    if (am.canScheduleExactAlarms()) {
        am.setExact(AlarmManager.RTC_WAKEUP, 10_000L, pi)
    }
}
