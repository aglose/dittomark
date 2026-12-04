package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    fun onDraw(c: Canvas) {}
    class A
    class B { val x = Canvas().getClipBounds() }
}
