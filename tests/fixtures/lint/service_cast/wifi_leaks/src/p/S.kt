package p

import android.app.Activity
import android.app.Application
import android.app.AlarmManager
import android.content.Context
import android.content.Context.WIFI_SERVICE
import android.content.ClipboardManager
import android.net.wifi.WifiManager
import android.net.wifi.WifiManager as WM
import android.app.AlarmManager as AM
import android.view.View

class WifiManagerX

class S1 : Activity() {
    private val pctx: Context = this
    val octx: Context = this
    private val pact: Activity = this

    fun a(ctx: Context, app: Application, act: Activity, v: View, any: Any) {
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
        val b1 = app.getSystemService(Context.WIFI_SERVICE)
        val b2 = act.getSystemService(Context.WIFI_SERVICE)
        val b4 = pctx.getSystemService(Context.WIFI_SERVICE)
        val b5 = octx.getSystemService(Context.WIFI_SERVICE)
        val b6 = pact.getSystemService(Context.WIFI_SERVICE)
        val b7 = ctx.applicationContext.getSystemService(Context.WIFI_SERVICE)
        val b8 = ctx.getApplicationContext().getSystemService(Context.WIFI_SERVICE)
        val b9 = act.getBaseContext().getSystemService(Context.WIFI_SERVICE)
        val l1: Context = ctx
        val b12 = l1.getSystemService(Context.WIFI_SERVICE)
        val l2 = act
        val b13 = l2.getSystemService(Context.WIFI_SERVICE)
        val b14 = (ctx).getSystemService(Context.WIFI_SERVICE)
        val b15 = ctx?.getSystemService(Context.WIFI_SERVICE)
        val b16 = getBaseContext().getSystemService(Context.WIFI_SERVICE)
    }
}

class App : Application() {
    fun f(ctx: Context) {
        getSystemService(Context.WIFI_SERVICE)
    }
    val p2 = getSystemService(Context.WIFI_SERVICE)
}

fun Context.top() = getSystemService(Context.WIFI_SERVICE)

object Plain {
}
