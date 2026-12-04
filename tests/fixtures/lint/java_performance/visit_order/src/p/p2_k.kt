package p
import android.graphics.Canvas
import android.graphics.Paint
object O {
    fun onDraw(c: Canvas) {}
    object Inner { init { Canvas().getClipBounds() }; fun f() {} }
}
