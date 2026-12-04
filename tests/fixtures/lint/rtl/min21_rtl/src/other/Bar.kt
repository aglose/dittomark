package other

import android.view.Gravity.*

object Gravity {
    const val LEFT = 1
    const val RIGHT = 2
}

fun pick(flag: Boolean): Int {
    val a = Gravity.LEFT
    val b = Gravity.RIGHT
    val c = android.view.Gravity.RIGHT
    val d = TOP
    return if (flag) a + b + c + d else 0
}
