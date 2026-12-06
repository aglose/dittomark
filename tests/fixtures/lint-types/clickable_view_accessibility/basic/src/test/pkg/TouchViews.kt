package test.pkg

import android.content.Context
import android.view.MotionEvent
import android.view.View

class MissingPerformClickView(ctx: Context) : View(ctx) {
    override fun onTouchEvent(event: MotionEvent): Boolean {
        return true
    }
}

class MissingCallsView(ctx: Context) : View(ctx) {
    override fun onTouchEvent(event: MotionEvent): Boolean {
        return true
    }

    override fun performClick(): Boolean {
        return true
    }
}

class GoodView(ctx: Context) : View(ctx) {
    override fun onTouchEvent(event: MotionEvent): Boolean {
        performClick()
        return true
    }

    override fun performClick(): Boolean {
        return super.performClick()
    }
}

abstract class AbstractTouchView(ctx: Context) : View(ctx) {
    override fun onTouchEvent(event: MotionEvent): Boolean = true
}

class BadTouchListener : View.OnTouchListener {
    override fun onTouch(v: View, event: MotionEvent): Boolean = false
}

class GoodTouchListener : View.OnTouchListener {
    override fun onTouch(v: View, event: MotionEvent): Boolean {
        v.performClick()
        return true
    }
}

class PlainCustomView(ctx: Context) : View(ctx)

fun wire(v: View, plain: PlainCustomView, good: GoodView) {
    plain.setOnTouchListener { view, _ ->
        view.performClick()
        true
    }
    good.setOnTouchListener { _, _ -> false }
    v.setOnTouchListener { view, _ ->
        view.performClick()
        true
    }
    v.setOnTouchListener(object : View.OnTouchListener {
        override fun onTouch(view: View, event: MotionEvent): Boolean = false
    })
}
