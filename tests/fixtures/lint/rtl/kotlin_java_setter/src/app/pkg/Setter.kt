package app.pkg

import android.view.Gravity
import android.widget.TextView

class KHolder { var gravity: Int = 0 }
fun take(g: Int) = g

// Not synthetic Java properties: lint sees each reference once.
fun portable(view: TextView, h: KHolder) {
    view.setGravity(Gravity.LEFT)
    h.gravity = Gravity.RIGHT
    var local = 0
    local = Gravity.LEFT
    view.gravity += Gravity.RIGHT
    take(local)
}
