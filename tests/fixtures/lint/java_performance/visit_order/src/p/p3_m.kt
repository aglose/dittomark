package p
import android.graphics.Canvas
import android.graphics.Paint
interface I {
    fun onDraw(c: Canvas) {}
    class Inner { val x = Canvas().getClipBounds() }
}
