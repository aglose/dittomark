package p

import android.content.Context
import android.provider.Settings
import android.provider.Settings.Secure
import android.provider.Settings.Secure.ANDROID_ID
import android.provider.Settings.Secure.getString
import com.google.android.gms.common.GooglePlayServicesNotAvailableException

open class Base(val s: String?)

class SecureIds {
    fun a(ctx: Context) {
        Settings.Secure.getString(ctx.contentResolver, Settings.Secure.ANDROID_ID)
        Secure.getString(ctx.contentResolver, ANDROID_ID)
        Secure.getString(ctx.contentResolver, "android" + "_id")
        Secure.getString(ctx.contentResolver, ("android_id"))
        Secure.getString(ctx.contentResolver, "android_id")
        Secure.getString(ctx.contentResolver, "${"android"}_id")
        android.provider.Settings.Secure.getString(ctx.contentResolver, Settings.System.ANDROID_ID)
        getString(ctx.contentResolver, "android_id")
        Settings.Secure.getString(ctx.contentResolver, android.provider.Settings.Secure.ANDROID_ID)
        Settings.System.getString(ctx.contentResolver, Settings.Secure.ANDROID_ID)
        Settings.Global.getString(ctx.contentResolver, "android_id")
        Settings.Secure.getString(ctx.contentResolver, "other")
        Settings.Secure.getString(ctx.contentResolver, Settings.Secure.BLUETOOTH_ON)
        Settings.Secure.getString(ctx.contentResolver, "android_$ctx")
        ctx.getString(1)
        try {
            Secure.getString(ctx.contentResolver, ANDROID_ID)
        } catch (e: GooglePlayServicesNotAvailableException) {
            Secure.getString(ctx.contentResolver, ANDROID_ID)
            run { Secure.getString(ctx.contentResolver, ANDROID_ID) }
            try {
            } catch (e2: Exception) {
                Secure.getString(ctx.contentResolver, ANDROID_ID)
            }
        } catch (e: Exception) {
            Secure.getString(ctx.contentResolver, ANDROID_ID)
        }
    }
}

class Twice(ctx: Context? = null) : Base(Secure.getString(ctx!!.contentResolver, ANDROID_ID)) {
    init {
        Secure.getString(ctx!!.contentResolver, ANDROID_ID)
    }
}

class Once(ctx: Context) : Base(Secure.getString(ctx.contentResolver, ANDROID_ID)) {
    init {
        Secure.getString(ctx.contentResolver, ANDROID_ID)
    }
}
