package app.pkg

import android.app.PendingIntent
import android.app.PendingIntent.FLAG_ONE_SHOT
import android.app.PendingIntent.getBroadcast
import android.content.Context
import android.content.Intent

const val MY_FLAGS = 0
const val MY_IMMUTABLE = PendingIntent.FLAG_IMMUTABLE

fun cases(c: Context, i: Intent, flags: Int) {
    PendingIntent.getActivity(c, 0, i, 0)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_IMMUTABLE)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_MUTABLE)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_UPDATE_CURRENT)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_ONE_SHOT)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_CANCEL_CURRENT)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_ONE_SHOT or PendingIntent.FLAG_IMMUTABLE)
    PendingIntent.getActivity(c, 0, i, FLAG_ONE_SHOT)
    PendingIntent.getActivity(c, 0, i, 0, null)
    PendingIntent.getActivities(c, 0, arrayOf(i), 0)
    PendingIntent.getService(c, 0, i, 0)
    PendingIntent.getBroadcast(c, 0, i, 0)
    PendingIntent.getForegroundService(c, 0, i, 0)
    getBroadcast(c, 0, i, 0)
    android.app.PendingIntent.getBroadcast(c, 0, i, 0)
    PendingIntent.getActivity(c, 0, i, flags)
    PendingIntent.getActivity(c, 0, i, MY_FLAGS)
    PendingIntent.getActivity(c, 0, i, MY_IMMUTABLE)
    PendingIntent.getActivity(c, 0, i, (0))
    PendingIntent.getActivity(c, 0, i, 0x40000000)
    PendingIntent.getActivity(c, 0, i, 0x04000000)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_IMMUTABLE and 0)
    PendingIntent.getActivity(c, 0, i,
        0)
    PendingIntent.getActivity(c, 0, i, -1)
    PendingIntent.getActivity(c, 0, i, 1 shl 26)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_IMMUTABLE.inv())
    PendingIntent.getActivity(c, 0, i, 0 + 0)
    PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_ONE_SHOT xor PendingIntent.FLAG_ONE_SHOT)
}
