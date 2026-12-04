package p
import android.graphics.Canvas
import android.graphics.Paint
interface I {
    val y: Rect get() = Canvas().getClipBounds()
    fun onDraw(c: Canvas) {}
}
fun onDraw(c: Canvas) {}
interface J {
    val y: Rect get() = Canvas().getClipBounds()
    fun onDraw(c: Canvas) {}
}
