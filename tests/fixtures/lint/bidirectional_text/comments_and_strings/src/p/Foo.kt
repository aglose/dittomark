package p

import android.app.Activity
import android.content.Context
import android.net.wifi.WifiManager
import android.os.Build
import android.provider.Settings
import android.telephony.TelephonyManager
import android.app.AlarmManager

// plain ‮ comment
/* block ‮
   comment */
/** kdoc ‮ */
class Foo : Activity() {
    val a = "abc‮def"
    val b = "x${a}‮ y"
    val c = """raw
‮ line"""
    val d = "ok‮\n"
    val e = 'c'

    fun f(ctx: Context) {
        val s = Settings.Secure.getString(ctx.contentResolver, Settings.Secure.ANDROID_ID)
        val s2 = Settings.Secure.getString(ctx.contentResolver, "android_id")
        val serial = Build.SERIAL
        val tm = (ctx.getSystemService(Context.TELEPHONY_SERVICE) as TelephonyManager).getDeviceId()
        val w = ctx.getSystemService(Context.WIFI_SERVICE) as AlarmManager
        val w2 = ctx.getSystemService(Context.WIFI_SERVICE) as WifiManager
        val w3 = getSystemService(Context.WIFI_SERVICE) as WifiManager
        val w4 = ctx.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        val w5 = (((ctx.getSystemService(Context.ALARM_SERVICE)))) as? WifiManager
    }
}
