package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    fun onDraw(c: Canvas) {}
    val y: Int
    class Inner { val x = Canvas().getClipBounds() }
}
