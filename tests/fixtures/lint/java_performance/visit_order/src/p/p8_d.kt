package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {
    val o = object { val y = 1; init { Canvas().getClipBounds() } }
}
