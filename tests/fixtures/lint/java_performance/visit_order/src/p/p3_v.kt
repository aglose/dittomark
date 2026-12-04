package p
import android.graphics.Canvas
import android.graphics.Paint
interface I {
    fun onDraw(c: Canvas) {}
    val y: Int get() = 1
    class Inner { val x = Canvas().getClipBounds() }
}
