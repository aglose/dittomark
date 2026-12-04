package p
import android.graphics.Canvas
import android.graphics.Paint
class C {
    constructor()
    fun onDraw(c: Canvas) {}
    class Inner { val x = Canvas().getClipBounds() }
}
