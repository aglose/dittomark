package p
import android.graphics.Canvas
import android.graphics.Paint
fun onDraw(c: Canvas) {
    val o = object { fun z() {}; val w = Canvas().getClipBounds() }
}
