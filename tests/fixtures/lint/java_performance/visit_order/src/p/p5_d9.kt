package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {}
inline fun <reified T> g() {}
object P { val x = Canvas().getClipBounds() }
