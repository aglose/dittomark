package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
interface I {
    companion object { val z = Canvas().getClipBounds() }
    fun onDraw(c: Canvas) {}
}
