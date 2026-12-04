package p
import android.graphics.Canvas
import android.graphics.Paint
object O {
    private fun onDraw(c: Canvas) {}
    private val y = 1
    object Inner { val x = Canvas().getClipBounds() }
}
