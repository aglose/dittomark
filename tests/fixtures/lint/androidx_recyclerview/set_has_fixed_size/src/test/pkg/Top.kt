package test.pkg

import androidx.recyclerview.widget.RecyclerView
import android.app.Activity

fun Activity.top(rv: RecyclerView) {
    rv.setHasFixedSize(true)
}

fun Activity.other() = findViewById<RecyclerView>(R.id.wrapped)

class H(val v: android.view.View) {
    val r = v.findViewById<RecyclerView>(test.pkg.R.id.wrapped)
}
