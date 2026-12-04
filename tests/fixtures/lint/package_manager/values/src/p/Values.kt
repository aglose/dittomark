package p

import android.Manifest
import android.Manifest.permission.CAMERA
import android.Manifest.permission.SET_ALARM
import android.content.pm.PackageManager

const val PERM = "android.permission.CAMERA"
const val PREFIX = "android.permission."
val nonConstPerm = "android.permission.CAMERA"
var topVar = "android.permission.A"
val withGetter: String get() = "android.permission.B"
val lazyPerm by lazy { "android.permission.C" }
val viaConst = PREFIX + "D"
val viaNonConst = nonConstPerm + "X"

class Holder(val ctorProp: String = "android.permission.C", ctorParam: String = "android.permission.D") {
    val member = "android.permission.E"
    init {
        pm!!.checkPermission("x", ctorParam)
    }
    fun g(pkg: String, pm: PackageManager) {
        pm.checkPermission(pkg, member)
        pm.checkPermission(pkg, ctorProp)
        pm.checkPermission(pkg, this.member)
        pm.checkPermission(pkg, "$member")
    }
    companion object { var pm: PackageManager? = null }
}

fun f(pm: PackageManager, pkg: String, def: String = "android.permission.F") {
    pm.checkPermission(pkg, "android.permission.CAMERA")
    pm.checkPermission("android.permission.CAMERA", pkg)
    pm.checkPermission(pkg, Manifest.permission.CAMERA)
    pm.checkPermission(pkg, android.Manifest.permission.READ_CONTACTS)
    pm.checkPermission(pkg, Manifest.permission.ADD_VOICEMAIL)
    pm.checkPermission(pkg, Manifest.permission_group.CAMERA)
    pm.checkPermission(pkg, CAMERA)
    pm.checkPermission(pkg, SET_ALARM)
    pm.checkPermission(pkg, PERM)
    pm.checkPermission(pkg, nonConstPerm)
    pm.checkPermission(pkg, topVar)
    pm.checkPermission(pkg, withGetter)
    pm.checkPermission(pkg, lazyPerm)
    pm.checkPermission(pkg, viaConst)
    pm.checkPermission(pkg, viaNonConst)
    pm.checkPermission(pkg, def)
    var localVar = "android.permission.G"
    pm.checkPermission(pkg, localVar)
    val local = "android.permission.H"
    pm.checkPermission(pkg, local)
    val base = "android.permission."
    val derived = base + "H"
    pm.checkPermission(pkg, derived)
    pm.checkPermission(pkg, "$base")
    pm.checkPermission(pkg, "${base}")
    pm.checkPermission(pkg, "${base}I")
    pm.checkPermission(pkg, "$PREFIX" + "J")
    pm.checkPermission(pkg, "${PREFIX}K")
    pm.checkPermission(pkg, "android.permission.${"J"}")
    pm.checkPermission(pkg, "android.permission." + "CAMERA")
    pm.checkPermission(pkg, "android.permission.M" + 1)
    pm.checkPermission(pkg, "android.permission")
    pm.checkPermission(pkg, "android.permission.")
    pm.checkPermission(pkg, "Android.permission.X")
    pm.checkPermission(pkg, """android.permission.RAW""")
    pm.checkPermission(pkg, "android\u002Epermission.X")
    pm.checkPermission(pkg, "\u0061ndroid.permission.X")
    pm.checkPermission(pkg, "\tandroid.permission.X")
    if (base == "x") {
        pm.checkPermission(pkg, base)
    }
    pm.checkPermission(pkg, (base))
    pm.checkPermission(pkg, base as String)
    pm.checkPermission(packageName = pkg, permName = "android.permission.CAMERA")
    pm.checkPermission(permName = "android.permission.CAMERA", packageName = "x")
    pm.checkPermission(pkg, "android.permission.CAMERA".trim())
    pm.checkPermission(pkg, if (true) "android.permission.A" else "b")
}
