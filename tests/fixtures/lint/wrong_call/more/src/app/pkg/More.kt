package app.pkg

import android.content.Context
import android.graphics.Canvas
import android.view.View as V
import android.widget.*
import androidx.appcompat.widget.AppCompatTextView

open class Base(c: Context) : V(c)

class Sub(c: Context) : Base(c) {
    private val child: TextView = TextView(context)
    private val other = child as V
    var label: String = ""

    fun x(any: Any, views: List<V>) {
        onDraw(Canvas())
        this@Sub.onMeasure(1, 2)
        super.onDraw(Canvas())
        super<Base>.onLayout(true, 1, 2, 3, 4)
        child.onDraw(Canvas())
        other.onMeasure(1, 2)
        (any as V).onDraw(Canvas())
        (any as? ImageView)?.onDraw(Canvas())
        val cast = any as LinearLayout
        cast.onLayout(true, 1, 2, 3, 4)
        views.forEach { v: V -> v.onDraw(Canvas()) }
        views.forEach { it.hashCode() }
        label.onDraw(1)
        val r = object : Runnable {
            override fun run() {
                super.onDraw(Canvas())
            }
        }
        val o = object : V(context) {
            override fun onMeasure(w: Int, h: Int) {
                super.onDraw(Canvas())
                super.onMeasure(w, h)
            }
        }
    }

    val p = run { super.onDraw(Canvas()) }

    fun onMeasure() {
        super.onMeasure(1, 2)
    }
}

class Lib(c: Context) : AppCompatTextView(c) {
    fun y() {
        onDraw(Canvas())
        super.onMeasure(1, 2)
    }
}

class Generic<T>(c: Context) : FrameLayout(c) {
    fun z() {
        fun onDraw(x: Canvas) {}
        onDraw(Canvas())
        onLayout(false, 0, 0, 0, 0)
    }
}

fun String.onDraw(x: Int) {}
