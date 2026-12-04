package app.pkg

import android.app.PendingIntent
import android.content.Context
import android.content.Intent

fun low(c: Context, i: Intent) {
    PendingIntent.getActivity(c, 0, i, 0)
}
