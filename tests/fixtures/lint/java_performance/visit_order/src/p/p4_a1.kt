package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    val y: Int get() = 1
    fun onDraw(c: Canvas) {}
    class Inner { val x = Canvas().getClipBounds() }
}
