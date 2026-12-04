package p

import android.app.Activity
import android.app.AlarmManager
import android.content.Context
import android.content.Context.WIFI_SERVICE
import android.content.Context.ALARM_SERVICE as ALARM
import android.content.ClipboardManager
import android.net.wifi.WifiManager
import android.net.wifi.WifiManager as WM
import android.app.AlarmManager as AM
import android.view.WindowManager

class WifiManagerX
class AlarmManager2

class Casts : Activity() {
    fun a(ctx: Context) {
        val a1 = ctx.getSystemService(Context.ALARM_SERVICE) as WifiManager
        val a2 = ctx.getSystemService(Context.ALARM_SERVICE) as AM
        val a3 = ctx.getSystemService(Context.WIFI_SERVICE) as WM
        val a4 = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val a5 = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as android.text.ClipboardManager
        val a6 = ctx.getSystemService(Context.ALARM_SERVICE) as android.net.wifi.WifiManager
        val a7 = ctx.getSystemService(Context.WIFI_SERVICE) as WifiManagerX
        val a8 = ctx.getSystemService(Context.WIFI_SERVICE) as p.WifiManagerX
        val a9 = ctx.getSystemService(WIFI_SERVICE) as AlarmManager
        val a10 = ctx.getSystemService(ALARM_SERVICE) as WifiManager
        val a11 = (ctx.getSystemService(Context.ALARM_SERVICE)) as? WifiManager?
        val a12 = ctx.getSystemService(Context.ALARM_SERVICE)
        val a13 = ctx.getSystemService(Context.ALARM_SERVICE) as Any
        val a14 = ctx.getSystemService("alarm") as WifiManager
        val a15 = ctx.getSystemService(Context.ALARM_SERVICE).toString()
        val a16 = ctx.getSystemService(ALARM) as WindowManager
        val a17 = ctx.getSystemService(android.content.Context.WINDOW_SERVICE) as AlarmManager
        val a18 = getSystemService(WINDOW_SERVICE) as WindowManager
        val a19 = getSystemService(WINDOW_SERVICE) as AlarmManager
        val a20 = ctx?.getSystemService(Context.ALARM_SERVICE) as AlarmManager2
        val a21 = ctx.getSystemService(Context.ALARM_SERVICE) as android.app.AlarmManager
        val a22 = ctx.getSystemService(WifiManager::class.java) as AlarmManager
        val a23 = (((ctx.getSystemService(Context.WINDOW_SERVICE)))) as WifiManager
        val ALARM_SERVICE = "alarm"
        val a24 = ctx.getSystemService(ALARM_SERVICE) as WifiManager
    }
    fun b(ALARM_SERVICE: String) = getSystemService(ALARM_SERVICE) as WifiManager
}
