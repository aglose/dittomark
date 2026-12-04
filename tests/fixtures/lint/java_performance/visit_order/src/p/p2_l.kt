package p
import android.graphics.Canvas
import android.graphics.Paint
object O {
    fun onDraw(c: Canvas) {
        Canvas().getClipBounds()
        val o = object { val z = Canvas().getClipBounds() }
        Canvas().getClipBounds()
        val q = object { fun z() = Canvas().getClipBounds() }
        Canvas().getClipBounds()
    }
}
