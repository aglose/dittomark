package app.pkg

import android.view.Gravity
import android.widget.LinearLayout
import android.widget.TextView

fun take(g: Int) = g

// Known gap: lint reports each of these twice. The value assigned to a synthetic property of a
// Java class (`setGravity`) is shown to the detector a second time, as the setter's argument;
// knowing that `gravity` is such a property takes types. lintel reports each once.
fun apply(view: TextView, layout: LinearLayout) {
    view.gravity = Gravity.LEFT
    layout.gravity = Gravity.LEFT or Gravity.RIGHT
    view.gravity = (Gravity.RIGHT)
    view.gravity = take(Gravity.LEFT)
}
