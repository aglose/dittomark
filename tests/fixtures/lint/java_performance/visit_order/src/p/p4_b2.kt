package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    fun onDraw(c: Canvas) {}
    interface J { val x: Rect get() = Canvas().getClipBounds() }
    interface K { fun x() = Canvas().getClipBounds() }
}
