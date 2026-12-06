package test.pkg

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.pm.PackageManager
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.location.LocationListener
import android.location.LocationManager
import android.net.ConnectivityManager
import android.os.Handler
import android.os.Vibrator
import android.telephony.TelephonyManager

class Calls(private val context: Context) {
    private val lm = context.getSystemService(LocationManager::class.java)
    private val tm = context.getSystemService(TelephonyManager::class.java)

    // Not in the manifest, normal permission: only the manifest half.
    fun network(cm: ConnectivityManager) {
        cm.activeNetworkInfo
        cm.getActiveNetworkInfo()
    }

    // In the manifest, normal permission: nothing.
    fun vibrate(v: Vibrator) {
        v.vibrate(100L)
    }

    // anyOf, none declared, both revocable: both halves.
    fun location(listener: LocationListener) {
        lm.requestLocationUpdates("gps", 1000L, 1f, listener)
        val last = lm.getLastKnownLocation("gps")
    }

    // Declared and revocable: only the check half.
    fun camera(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        cm.openCamera("0", cb, h)
    }

    // A check before the call, anywhere in the function.
    fun checked(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        if (context.checkSelfPermission("android.permission.CAMERA") != PackageManager.PERMISSION_GRANTED) {
            return
        }
        cm.openCamera("0", cb, h)
    }

    // The check after the call does not count.
    fun checkedAfter(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        cm.openCamera("0", cb, h)
        context.checkSelfPermission("android.permission.CAMERA")
    }

    fun caught(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        try {
            cm.openCamera("0", cb, h)
        } catch (e: SecurityException) {
        }
    }

    fun caughtBroadly(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        try {
            cm.openCamera("0", cb, h)
        } catch (e: Exception) {
        }
    }

    fun inLambda(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        listOf(1).forEach { cm.openCamera("0", cb, h) }
    }

    fun inTryAroundLambda(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        try {
            listOf(1).forEach { cm.openCamera("0", cb, h) }
        } catch (e: SecurityException) {
        }
    }

    @androidx.annotation.RequiresPermission(android.Manifest.permission.CAMERA)
    fun passedOn(cm: CameraManager, cb: CameraDevice.StateCallback, h: Handler) {
        cm.openCamera("0", cb, h)
    }

    @androidx.annotation.RequiresPermission(anyOf = [android.Manifest.permission.ACCESS_FINE_LOCATION, android.Manifest.permission.ACCESS_COARSE_LOCATION])
    fun locationPassedOn() {
        lm.getLastKnownLocation("gps")
    }

    fun phone(): String? = tm.line1Number

    // A conditional requirement: not reported below targetSdk 31's exact-alarm case.
    fun alarm(am: AlarmManager, pi: PendingIntent) {
        am.setExact(AlarmManager.RTC, 0L, pi)
    }

    val field = lm.getLastKnownLocation("network")

    init {
        lm.getLastKnownLocation("passive")
    }
}
