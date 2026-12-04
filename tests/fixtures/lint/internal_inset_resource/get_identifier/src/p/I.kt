package p

import android.app.Activity
import android.content.Context
import android.content.res.Resources
import androidx.appcompat.app.AppCompatActivity

const val NAV = "navigation_bar_height"
val TOP = "status_bar_height"
var TOPVAR = "status_bar_height"

class Other { fun getIdentifier(a: String, b: String, c: String) = 0 }

fun g(context: Context, res: Resources, r2: Resources?, activity: Activity, compat: AppCompatActivity, any: Any, other: Other) {
    context.resources.getIdentifier("status_bar_height", "dimen", "android")
    context.getResources().getIdentifier("status_bar_height_portrait", "dimen", "android")
    activity.resources.getIdentifier("status_bar_height", "dimen", "android")
    compat.resources.getIdentifier("status_bar_height", "dimen", "android")
    res.getIdentifier("status_bar_height_landscape", "dimen", "android")
    res.getIdentifier("navigation_bar_height_landscape", "dimen", "android")
    res.getIdentifier(NAV, "dimen", "android")
    res.getIdentifier(TOP, "dimen", "android")
    res.getIdentifier(TOPVAR, "dimen", "android")
    res.getIdentifier("navigation_" + "bar_width", "dimen", "android")
    res.getIdentifier("navigation_bar_width", "dimen", "android")
    res.getIdentifier("status_bar_height", "dimen", "com.example")
    res.getIdentifier("status_bar_height", "integer", "android")
    res.getIdentifier("foo", "dimen", "android")
    res.getIdentifier("android:dimen/status_bar_height", null, null)
    res.getIdentifier("status_bar_height", "dimen")
    r2?.getIdentifier("status_bar_height", "dimen", "android")
    r2!!.getIdentifier("status_bar_height", "dimen", "android")
    (any as Resources).getIdentifier("status_bar_height", "dimen", "android")
    Resources.getSystem().getIdentifier("status_bar_height", "dimen", "android")
    android.content.res.Resources.getSystem().getIdentifier("navigation_bar_width", "dimen", "android")
    Other().getIdentifier("status_bar_height", "dimen", "android")
    other.getIdentifier("status_bar_height", "dimen", "android")
    val local = "status_bar_height"
    res.getIdentifier(local, "dimen", "android")
    res.getIdentifier("${"status"}_bar_height", "dimen", "android")
    res.getIdentifier("${local}", "dimen", "android")
    res.getIdentifier(name = "status_bar_height", defType = "dimen", defPackage = "android")
    res.getIdentifier("""status_bar_height""", "dimen", "android")
    res.getIdentifier("status_bar_height", "dimen", "android")
    res
        .getIdentifier("status_bar_height", "dimen", "android")
}

class C(val res: Resources) {
    val member = "status_bar_height"
    private val dimen = "dimen"
    val noInit: String get() = "status_bar_height"
    fun f() {
        res.getIdentifier(member, "dimen", "android")
        res.getIdentifier("status_bar_height", dimen, "android")
        res.getIdentifier(noInit, "dimen", "android")
    }
}

class Twice(val res: Resources, val id: Int = res.hashCode() + Resources.getSystem().getIdentifier("status_bar_height", "dimen", "android"))
