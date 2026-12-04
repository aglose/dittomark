package p

import android.content.Context
import android.widget.Toast

class Durations {
    fun a(c: Context, d: Int) {
        Toast.makeText(c, "x", 5000).show()
        Toast.makeText(c, "x", (2000)).show()
        Toast.makeText(c, R_STRING, 0).show()
        android.widget.Toast.makeText(c, "x", 1).show()
        Toast.makeText(c, "x", Toast.LENGTH_SHORT).show()
        Toast.makeText(c, "x", d).show()
        Toast.makeText(c, "x", -1).show()
        Toast.makeText(c, "x", 1 + 1).show()
    }

    companion object {
        const val R_STRING = 1
    }
}
