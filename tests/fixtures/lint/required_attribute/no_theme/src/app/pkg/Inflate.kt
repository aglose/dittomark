package app.pkg

import android.content.Context
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

class Loader {
    fun inflate(layout: Int, parent: ViewGroup?): Int = layout
}

fun inflateAll(context: Context, inflater: LayoutInflater, parent: ViewGroup, loader: Loader) {
    View.inflate(context, R.layout.k_view, null)
    inflater.inflate(root = null, resource = R.layout.k_named)
    inflater.inflate(R.layout.k_three, null, false)
    inflater.inflate(android.R.layout.simple_list_item_1, null)
    inflater.inflate(R.layout.k_notnull, parent)
    loader.inflate(app.pkg.R.layout.k_qualified, null)
    loader.inflate(R.string.k_other, null)
}
