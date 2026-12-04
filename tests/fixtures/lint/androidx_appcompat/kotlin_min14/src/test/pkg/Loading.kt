package test.pkg

import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.res.ColorStateList
import android.content.res.Resources
import android.graphics.PorterDuff
import android.graphics.drawable.Drawable
import android.view.View
import android.widget.Button
import android.widget.TextView

class Holder(private val ctx: Context, val res: Resources?, val tv: TextView) {
    var prop: Drawable? = null

    fun f(context: Context, theme: Resources.Theme, list: ColorStateList?, view: View) {
        context.getDrawable(1)
        context?.getDrawable(2)
        ctx.getDrawable(3)
        res?.getDrawable(4)
        res!!.getDrawable(5, theme)
        res.getColorStateList(6)
        res.getColorStateList(7, theme)
        context.getColorStateList(8)
        (context).getDrawable(9)
        checkNotNull(context.getDrawable(10)).mutate()
        tv.setCompoundDrawableTintList(list)
        tv.setCompoundDrawableTintMode(PorterDuff.Mode.SRC)
        tv.compoundDrawableTintList = list
        tv?.compoundDrawableTintMode = null
        val x = tv.compoundDrawableTintList
        val local: Context = context
        local.getDrawable(11)
        prop = context.getDrawable(13)
        this.prop = context.getDrawable(14)
        var v: Drawable? = null
        v = context.getDrawable(15)
        val r = { c: Context -> c.getDrawable(16) }
        val other = Other()
        other.getDrawable(18)
    }

    fun g(activity: Activity, app: Application, button: Button, list: ColorStateList) {
        activity.getDrawable(19)
        app.getDrawable(20)
        button.setCompoundDrawableTintList(list)
    }

    fun shadow(ctx: Other) {
        ctx.getDrawable(21)
    }
}

class Other {
    fun getDrawable(id: Int): Drawable? = null
}

fun top(resources: Resources) {
    val d = resources.getDrawable(22)
}
