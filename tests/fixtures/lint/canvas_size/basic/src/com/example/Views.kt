package com.example

import android.content.Context
import android.graphics.Canvas
import android.graphics.ColorFilter
import android.graphics.PixelFormat
import android.graphics.drawable.Drawable
import android.view.View
import android.widget.TextView

class MyView(context: Context) : View(context) {
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = canvas.width
        val h = canvas.getHeight()
        val ok = width + height + getWidth()
        val nested = canvas.width.toFloat() / canvas.height
        listOf(1).forEach { val x = canvas.width }
        val r = object : Runnable { override fun run() { canvas.getWidth() } }
        val other: Canvas? = null
        other?.width
        other!!.height
        (other as Canvas).width
    }

    fun helper(canvas: Canvas) = canvas.width
}

class MyText(context: Context) : TextView(context) {
    override fun draw(canvas: Canvas) {
        super.draw(canvas)
        canvas.width
    }
    fun draw(canvas: Canvas, extra: Int) {
        canvas.width
    }
}

class MyDrawable : Drawable() {
    override fun draw(canvas: Canvas) {
        val w = canvas.width
        val h = canvas.getHeight()
    }
    override fun setAlpha(alpha: Int) {}
    override fun setColorFilter(colorFilter: ColorFilter?) {}
    @Deprecated("") override fun getOpacity(): Int = PixelFormat.OPAQUE
}

class NotView {
    fun onDraw(canvas: Canvas) {
        canvas.width
    }
}
