package app.pkg

import android.view.LayoutInflater
import android.view.ViewGroup

fun inflate(inflater: LayoutInflater, parent: ViewGroup) {
    inflater.inflate(R.layout.inflated_kt, null)
    inflater.inflate(R.layout.inflated_parent_kt, parent, false)
}
