package p
import android.graphics.Canvas
import android.graphics.Paint
class C {
    val y: Int get() = 1
    fun onDraw(c: Canvas) {}
}
class D { val x = Canvas().getClipBounds() }
