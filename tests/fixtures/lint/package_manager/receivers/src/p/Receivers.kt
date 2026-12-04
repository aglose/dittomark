package p

import android.app.Activity
import android.app.Service
import android.content.Context
import android.content.ContextWrapper
import android.content.Intent
import android.content.pm.PackageManager
import android.os.IBinder


class Own {
    fun checkPermission(a: String, b: String) = 0
    val packageManager = this
}

class A : Activity() {
    fun x(pkg: String) {
        packageManager.checkPermission(pkg, "android.permission.CAMERA")
        getPackageManager().checkPermission(pkg, "android.permission.CAMERA")
        this.packageManager.checkPermission(pkg, "android.permission.CAMERA")
        checkPermission("android.permission.CAMERA", 1, 2)
        packageManager.checkPermission("android.permission.CAMERA", pkg)
        listOf(1).forEach { packageManager.checkPermission(pkg, "android.permission.CAMERA") }
    }
}

class S : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
    fun y() = packageManager.checkPermission("x", "android.permission.CAMERA")
}

class Plain {
    val packageManager: PackageManager? = null
    fun z(o: Own) {
        packageManager?.checkPermission("x", "android.permission.CAMERA")
        o.packageManager.checkPermission("x", "android.permission.CAMERA")
    }
}

fun Context.ext(pkg: String) {
    packageManager.checkPermission(pkg, "android.permission.CAMERA")
}

fun f(pm: PackageManager, c: Context, w: ContextWrapper, pkg: String, o: Own, any: Any, npm: PackageManager?) {
    pm.checkPermission(pkg, "android.permission.CAMERA")
    npm?.checkPermission(pkg, "android.permission.CAMERA")
    npm!!.checkPermission(pkg, "android.permission.CAMERA")
    (any as PackageManager).checkPermission(pkg, "android.permission.CAMERA")
    c.packageManager.checkPermission(pkg, "android.permission.CAMERA")
    c.getPackageManager().checkPermission(pkg, "android.permission.CAMERA")
    c.packageManager?.checkPermission(pkg, "android.permission.CAMERA")
    (c as Context).packageManager.checkPermission(pkg, "android.permission.CAMERA")
    (any as Context).packageManager.checkPermission(pkg, "android.permission.CAMERA")
    w.packageManager.checkPermission(pkg, "android.permission.CAMERA")
    o.checkPermission(pkg, "android.permission.CAMERA")
    o.packageManager.checkPermission(pkg, "android.permission.CAMERA")
    val local = c.packageManager
    local.checkPermission(pkg, "android.permission.CAMERA")
    val typed: PackageManager = pm
    typed.checkPermission(pkg, "android.permission.CAMERA")
    pm.run { checkPermission(pkg, "android.permission.CAMERA") }
    pm.apply { checkPermission(pkg, "android.permission.CAMERA") }
    with(pm) { checkPermission(pkg, "android.permission.CAMERA") }
    c.apply { packageManager.checkPermission(pkg, "android.permission.CAMERA") }
    pm.let { it.checkPermission(pkg, "android.permission.CAMERA") }
    o.run { checkPermission(pkg, "android.permission.CAMERA") }
    with(c) { getPackageManager().checkPermission(pkg, "android.permission.CAMERA") }
}
