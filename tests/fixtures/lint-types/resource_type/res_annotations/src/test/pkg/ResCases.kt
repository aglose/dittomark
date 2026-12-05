package test.pkg

import android.content.res.Resources
import android.graphics.Paint
import android.widget.ImageView
import android.widget.TextView
import androidx.annotation.AnyRes
import androidx.annotation.ColorInt
import androidx.annotation.ColorRes
import androidx.annotation.DimenRes
import androidx.annotation.DrawableRes
import androidx.annotation.IdRes
import androidx.annotation.LayoutRes
import androidx.annotation.StringRes

fun takeString(@StringRes id: Int) {}
fun takeDrawable(@DrawableRes id: Int) {}
fun takeColorRes(@ColorRes id: Int) {}
fun takeColorInt(@ColorInt color: Int) {}
fun takeDimen(@DimenRes id: Int) {}
fun takeId(@IdRes id: Int) {}
fun takeLayout(@LayoutRes id: Int) {}
fun takeAny(@AnyRes id: Int) {}

open class ResBase {
    open fun load(@StringRes id: Int) {}
}
class ResSub : ResBase() {
    override fun load(id: Int) {}
}

fun testResourceTypes(
    res: Resources,
    tv: TextView,
    iv: ImageView,
    paint: Paint,
    unknown: Int,
) {
    // Valid
    takeString(R.string.hello)
    takeString(android.R.string.ok)
    takeDrawable(R.drawable.icon)
    takeDrawable(R.mipmap.launcher)
    takeColorRes(R.color.red)
    takeColorInt(0xFFFF0000.toInt())
    takeDimen(R.dimen.pad)
    takeId(R.id.title)
    takeLayout(R.layout.main)
    takeAny(R.string.hello)
    takeAny(R.drawable.icon)
    takeString(unknown)

    // Wrong resource type -> ResourceType
    takeString(R.drawable.icon)
    takeString(R.id.title)
    takeDrawable(R.string.hello)
    takeColorRes(R.string.hello)
    takeDimen(R.layout.main)
    takeId(R.color.red)
    takeLayout(R.dimen.pad)

    // Raw literal passed to @StringRes
    takeString(42)
    takeString(0)

    // ResourceAsColor: passing R.color.* to @ColorInt
    takeColorInt(R.color.red)
    takeColorInt(android.R.color.black)
    takeColorInt(R.string.hello)

    // Inherited
    ResSub().load(R.drawable.icon)
    ResSub().load(R.string.hello)

    // Android SDK external annotations
    res.getString(R.drawable.icon)
    res.getString(R.string.hello)
    tv.setTextColor(R.color.red)
    paint.setColor(R.color.red)
    iv.setImageResource(R.string.hello)
    iv.setImageResource(R.drawable.icon)
}
