package app.pkg

import android.view.Gravity
import android.view.Gravity as G
import android.view.Gravity.RIGHT
import android.widget.TextView

class Holder(var gravity: Int)

fun take(g: Int) = g

fun apply(view: TextView, h: Holder) {
    view.setGravity(Gravity.LEFT)
    val x = Gravity.LEFT
    var y = Gravity.RIGHT or Gravity.TOP
    y = Gravity.START
    y = android.view.Gravity.LEFT
    y = G.RIGHT
    y = RIGHT
    h.gravity = Gravity.RIGHT
    take(Gravity.LEFT)
    view.gravity += Gravity.LEFT
    val z = if (y > 0) Gravity.LEFT else Gravity.RIGHT
    val w = Gravity
        .LEFT
    val s = "${Gravity.LEFT}"
    val t = Gravity::LEFT
    when (y) { Gravity.LEFT -> {} }
    val LEFT = 3
    y = LEFT
    y = Other.LEFT
    y = Other.Gravity.LEFT
}

@Suppress("RtlHardcoded")
fun suppressed(): Int {
    return Gravity.LEFT
}

object Other {
    const val LEFT = 1
    const val RIGHT = 2
    object Gravity {
        const val LEFT = 1
    }
}

val top = Gravity.RIGHT
const val c = Gravity.LEFT
fun def(g: Int = Gravity.LEFT) = g
