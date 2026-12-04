package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas, r: Rect = Canvas().getClipBounds()) {}
fun onMeasure(w: Int, h: Int = Paint().hashCode()) {}
