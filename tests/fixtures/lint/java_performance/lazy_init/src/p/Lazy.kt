package p
import android.graphics.Canvas
import android.graphics.Paint
import android.view.View

class K {
    var p: Paint? = null
    fun onDraw(c: Canvas) {
        if (p == null) { p = Paint() ?: p }
        if (p == null) { p = c.let { Paint() } }
        when { p == null -> { p = Paint() } }
        val q = if (p == null) Paint() else Paint()
        if (p == null) { p = null } else if (c == null) { Paint() }
        if (Paint() == null) { p = null }
        if (p == null) { this.p = null; Paint() }
        if (this.p == null) { this.p = null; Paint() }
        if (p == null) { p += null; Paint() }
        if (p == null) { (p) = null; Paint() }
        if (p == null) { p = null; Paint() } else Paint()
        if (p == null || c.hashCode() == 0) p = Paint()
        if (p?.color == null) { p = Paint() }
        if (p!! == null) { p = Paint() }
        if ((p) is Paint) { p = Paint() }
        if (p in listOf(null)) { p = Paint() }
        if (p to 1 == null) { p = Paint() }
        if (`p` == null) { `p` = Paint() }
        if (this@K.p == null) { p = Paint() }
        if (super.hashCode() == 0) { hashCode = Paint() }
        if (p === null) { p = Paint() }
        if (p == null) p = Paint() else Unit
        do { p = Paint() } while (p == null)
    }
    var hashCode: Any? = null
    private operator fun Paint?.plus(x: Nothing?): Paint? = this
}
