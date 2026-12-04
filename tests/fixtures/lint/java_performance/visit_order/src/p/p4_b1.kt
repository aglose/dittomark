package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    class B { val x = Canvas().getClipBounds() }
    fun onDraw(c: Canvas) {}
}
