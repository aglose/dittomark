package p
import android.graphics.Canvas
import android.graphics.Paint
class C {
    fun onDraw(c: Canvas) {}
    class Inner { val x = Canvas().getClipBounds() }
}
