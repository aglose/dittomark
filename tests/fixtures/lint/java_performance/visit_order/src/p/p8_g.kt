package p
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
fun onDraw(c: Canvas) {}
enum class E { A(Canvas().getClipBounds()); constructor(r: Rect) }
