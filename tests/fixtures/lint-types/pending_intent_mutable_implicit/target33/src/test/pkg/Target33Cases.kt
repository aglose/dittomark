package test.pkg

import android.app.PendingIntent
import android.content.Context
import android.content.Intent

fun warnOnTarget33(ctx: Context) {
    PendingIntent.getActivity(ctx, 0, Intent("test.ACTION"), PendingIntent.FLAG_MUTABLE)
}
