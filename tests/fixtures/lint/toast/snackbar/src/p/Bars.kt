package p

import android.view.View
import com.google.android.material.snackbar.Snackbar

class Bars {
    fun a(v: View) {
        Snackbar.make(v, "x", Snackbar.LENGTH_SHORT)
        Snackbar.make(v, "x", Snackbar.LENGTH_SHORT).show()
        Snackbar.make(v, "x", 5000).show()
        com.google.android.material.snackbar.Snackbar.make(v, "y", Snackbar.LENGTH_LONG)
        val unused = Snackbar.make(v, "z", Snackbar.LENGTH_LONG)
        val bar = Snackbar.make(v, "w", Snackbar.LENGTH_LONG)
        bar.show()
    }
}
