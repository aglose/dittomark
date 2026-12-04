package p
import android.graphics.Canvas
import android.graphics.Paint
fun onDraw(c: Canvas) {
    val o = object { private val z = 1 }
    Canvas().getClipBounds()
}
