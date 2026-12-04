package p

import android.content.Context
import android.os.Build
import android.os.Build.SERIAL
import android.os.Build.SERIAL as SER
import android.provider.Settings
import android.provider.Settings.Secure
import android.provider.Settings.Secure.ANDROID_ID
import android.provider.Settings.Secure.getString
import android.telephony.TelephonyManager
import android.bluetooth.BluetoothAdapter
import android.net.wifi.WifiInfo
import com.google.android.gms.common.GooglePlayServicesNotAvailableException


class H {
    fun r1() {
        val c = Class.forName("android.os.SystemProperties")
        val get = c.getMethod("get", String::class.java)
        val serial = get.invoke(null, "ro.serialno") as String
        val again = get.invoke(null, "ro.serialno") as String
    }

    fun r2(ctx: Context, key: String): String {
        val c = Class.forName("android.os.SystemProperties")
        val get = c.getMethod("get", String::class.java)
        return get.invoke(c, key) as String
    }

    fun r3(ctx: Context) {
        r2(ctx, "ro.serialno")
        r2(ctx, "other")
        this.r2(ctx, "ro.serialno")
        try { r2(ctx, "ro.serialno") } catch (e: GooglePlayServicesNotAvailableException) { r2(ctx, "ro.serialno") }
    }
    inner class In { fun q(ctx: Context) { r2(ctx, "ro.serialno") } }
}

fun t2(key: String): String {
    val c = Class.forName("android.os.SystemProperties")
    val get = c.getMethod("get", String::class.java)
    return get.invoke(null, (key)) as String
}

fun t3() { t2("ro.serialno") }

fun t4() {
    var c: Class<*>? = null
    c = Class.forName("android.os.SystemProperties")
    val get = c!!.getMethod("get", String::class.java)
    get.invoke(null, "ro.serialno")
    val m = Class.forName("android.os.SystemProperties").getMethod("get", String::class.java)
    m.invoke(null, "ro.serialno")
}

class Other2 {
    fun loadOther() {
        val c = Class.forName("android.os.Other")
        val get = c.getMethod("get", String::class.java)
        get.invoke(null, "ro.serialno")
    }
    fun wrongMethod() {
        val c = Class.forName("android.os.SystemProperties")
        val get = c.getMethod("set", String::class.java)
        get.invoke(null, "ro.serialno")
    }
    fun otherKey() {
        val c = Class.forName("android.os.SystemProperties")
        val get = c.getMethod("get", String::class.java)
        get.invoke(null, "ro.build.id")
        get.invoke(null, "ro.serialno")
    }
}
