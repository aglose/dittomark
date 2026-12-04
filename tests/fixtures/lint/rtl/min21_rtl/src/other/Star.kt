package other.star

import android.view.*
import android.view.Gravity.*

fun pick(): Int {
    val a = Gravity.LEFT
    val b = LEFT
    val c = RIGHT
    return a + b + c + Gravity.CENTER
}
