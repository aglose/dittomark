package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {}
private val t get() = 1
object P { val x = Canvas().getClipBounds() }
