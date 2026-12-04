package app.pkg

import android.content.Context
import android.content.res.Resources
import android.util.AttributeSet
import android.widget.*

class StarView(context: Context, attrs: AttributeSet?) : LinearLayout(context, attrs) {
    private val theme2: Resources.Theme = context.theme
    init {
        theme2.obtainStyledAttributes(attrs, R.styleable.Other, 0, 0)
        context.obtainStyledAttributes(attrs, R.styleable.Other)
    }

    companion object {
        fun make(context: Context) = context.obtainStyledAttributes(null, R.styleable.Other)
    }

    class Params(c: Context, attrs: AttributeSet?) : LinearLayout.LayoutParams(c, attrs) {
        init {
            c.obtainStyledAttributes(attrs, R.styleable.Other)
        }
    }

    fun local(attrs: AttributeSet?) {
        val context = 1
        getContext().obtainStyledAttributes(attrs, R.styleable.Other)
    }
}

class TopParams(c: Context, attrs: AttributeSet?) : android.widget.FrameLayout.LayoutParams(c, attrs) {
    init {
        c.obtainStyledAttributes(attrs, R.styleable.Other)
    }
}
