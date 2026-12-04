package app.pkg

import android.content.Intent
import android.provider.Settings
import android.provider.Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS

fun f(): List<Any> {
    val a = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
    val b = Intent(ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
    val c = android.provider.Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS
    val d = Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS
    val e = Settings::ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS
    return listOf(a, b, c, d, e)
}
