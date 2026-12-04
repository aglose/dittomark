package app.pkg

import android.content.Context
import android.util.AttributeSet
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.TextView
import androidx.core.content.withStyledAttributes

open class MyView(context: Context, attrs: AttributeSet?) : View(context, attrs) {
    init {
        val a = context.obtainStyledAttributes(attrs, R.styleable.MyView)
        val b = context.obtainStyledAttributes(attrs, R.styleable.Other)
        val c = context.obtainStyledAttributes(R.styleable.Other)
        val d = context.obtainStyledAttributes(attrs, R.styleable.Other, 0, 0)
        val e = context.theme.obtainStyledAttributes(attrs, R.styleable.Other, 0, 0)
        context.withStyledAttributes(attrs, R.styleable.Other) { }
        context.withStyledAttributes(attrs, R.styleable.Other, 0, 0) { }
        context.withStyledAttributes(0, R.styleable.Other) { }
        val f = context.obtainStyledAttributes(attrs, app.pkg.R.styleable.Other)
    }

    fun later(attrs: AttributeSet?) {
        val a = context.obtainStyledAttributes(attrs, R.styleable.Other)
        val b = getContext().obtainStyledAttributes(attrs, R.styleable.Other)
    }
}

class Other2(context: Context) : TextView(context) {
    init {
        context.obtainStyledAttributes(null, R.styleable.MyView)
    }
}

class NotAView(val context: Context) {
    fun f() = context.obtainStyledAttributes(null, R.styleable.MyView)
}

class MyLayout(context: Context) : FrameLayout(context) {
    class LayoutParams(c: Context, attrs: AttributeSet?) : FrameLayout.LayoutParams(c, attrs) {
        init {
            c.obtainStyledAttributes(attrs, R.styleable.MyLayout_Layout)
            c.obtainStyledAttributes(attrs, R.styleable.MyView)
        }
    }
    class Params2(c: Context, attrs: AttributeSet?) : ViewGroup.MarginLayoutParams(c, attrs) {
        init {
            c.obtainStyledAttributes(attrs, R.styleable.Other)
        }
    }
}

class Derived(context: Context) : MyView(context, null) {
    init {
        context.obtainStyledAttributes(null, R.styleable.MyView)
    }
}
