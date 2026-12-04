package app.pkg

import android.view.LayoutInflater
import android.view.ViewGroup

fun inflate(inflater: LayoutInflater) {
    inflater.inflate(R.layout.inflated, null)
    inflater.inflate(R.layout.inflated_paren, (null))
}
