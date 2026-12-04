package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {}
interface I { val p: Int }
object P { val x = Canvas().getClipBounds() }
