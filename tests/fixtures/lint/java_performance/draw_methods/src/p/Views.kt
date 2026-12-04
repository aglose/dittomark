package p

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.view.View

class V1(ctx: Context) : View(ctx) {
    val f1 = Canvas().getClipBounds()
    init { Canvas().getClipBounds() }
    override fun onDraw(canvas: Canvas) {
        val r = canvas.getClipBounds()
        val p = Paint()
        val lam = { Paint() }
        fun local() { Paint() }
        val after = canvas.getClipBounds()
        val o = object : Runnable { override fun run() {} }
        val after2 = canvas.getClipBounds()
        val p2 = Paint()
    }
    class Inner { val x = Canvas().getClipBounds() }
}

class V2(ctx: Context) : View(ctx) {
    val f2 = Canvas().getClipBounds()
    override fun onDraw(canvas: Canvas) {
        val o = object : Runnable {
            val inObjField = canvas.getClipBounds()
            override fun run() {}
        }
        val p = Paint()
        val r = canvas.getClipBounds()
    }
    override fun onMeasure(w: Int, h: Int) {
        val bm = Bitmap.createBitmap(1, 1, Bitmap.Config.ARGB_8888)
        val bm2 = BitmapFactory.decodeFile("x")
        val b3 = android.graphics.Bitmap.createScaledBitmap(bm, 1, 1, true)
        val p = android.graphics.Paint()
        throw IllegalStateException()
    }
    fun layout(a: Int, b: Int, c: Int, d: Int, e: Int) { Paint() }
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) { Paint() }
    fun onDraw(c: Canvas?, x: Int) { Paint() }
}

val top1 = Canvas().getClipBounds()
fun onDraw(c: Canvas) { Paint(); c.getClipBounds() }
val top2 = Canvas().getClipBounds()
