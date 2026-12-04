package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect

class C {
    var n = 0
    var p: Paint? = null
    internal fun onDraw(c: Canvas) { Paint() }
    @JvmName("foo") fun onMeasure(a: Int, b: Int) { Paint() }
    fun Int.onMeasure(b: Int) { Paint() }
    suspend fun onDraw(c: Canvas) { Paint() }
    fun onMeasure(a: kotlin.Int, b: Int) {
        if (n == 0) { n += 1; Paint() }
        if (n == 0) { n++; Paint() }
        val x = Paint() ?: p
        val o = object { init { Paint() } }
        Paint()
    }
    fun onDraw(c: android.graphics.Canvas?) {
        val l = Integer(
            5)
        val m = Integer(5 +
            6)
        c!!.getClipBounds().width()
        c.getClipBounds()?.width()
        c.let { it }.getClipBounds()
        (c.getClipBounds())
        val q = c!!.toString().length.toString().also { c.getClipBounds() }
    }
    fun onDraw(c: Canvas, vararg x: Int) { Paint() }
    fun <T> onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) { Paint() }
    fun layout(l: Int, t: Int, r: Int, b: Int) { val f = fun() { Paint() }; Paint() }
}
