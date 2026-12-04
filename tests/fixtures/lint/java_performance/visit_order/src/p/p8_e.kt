package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {}
interface I { companion object { init { Canvas().getClipBounds() } } }
