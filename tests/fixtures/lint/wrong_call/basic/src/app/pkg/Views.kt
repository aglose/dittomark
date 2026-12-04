package app.pkg

import android.content.Context
import android.graphics.Canvas
import android.view.View
import android.widget.LinearLayout

class MyView(context: Context) : View(context) {
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        post { super.onDraw(canvas) }
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
        super.onLayout(true, 0, 0, 1, 1)
        super.onDraw(Canvas())
        onDraw(Canvas())
        this.onDraw(Canvas())
        post { onDraw(Canvas()) }
        fun local() {
            super.onDraw(Canvas())
        }
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        super.onMeasure(1, 2)
        onMeasure(1, 2)
        onDraw(1, 2)
        onDraw()
    }

    fun onDraw(a: Int, b: Int) {}

    val prop: Int
        get() {
            onDraw(Canvas())
            return 1
        }

    init {
        onDraw(Canvas())
        super.onDraw(Canvas())
    }
}

class MyLayout(context: Context) : LinearLayout(context) {
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        super.onLayout(changed, l, t, r, b)
        super.onMeasure(l, t)
        onDraw(Canvas())
    }
}

class FqView(context: Context) : android.widget.TextView(context) {
    fun x() {
        onMeasure(1, 2)
    }
}

class NotAView {
    fun onDraw(c: Canvas) {}
    fun onMeasure(a: Int, b: Int) {}
    fun x() {
        onDraw(Canvas())
        this.onMeasure(1, 2)
    }
}

fun topLevel(v: View) {
    v.onDraw(Canvas())
}
