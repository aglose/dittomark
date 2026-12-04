package app.pkg

import android.view.Gravity
import android.widget.LinearLayout
import android.widget.TextView

fun take(g: Int) = g

// lint reports each of these twice: the value assigned to a synthetic property of a Java class
// (`setGravity`) is shown to the detector a second time, as the setter's argument.
fun apply(view: TextView, layout: LinearLayout) {
    view.gravity = Gravity.LEFT
    layout.gravity = Gravity.LEFT or Gravity.RIGHT
    view.gravity = (Gravity.RIGHT)
    view.gravity = take(Gravity.LEFT)
}
