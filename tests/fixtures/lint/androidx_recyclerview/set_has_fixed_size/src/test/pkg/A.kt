package test.pkg

import android.app.Activity
import android.view.View
import androidx.recyclerview.widget.RecyclerView

class A : Activity() {
    fun one(root: View) {
        val rv: RecyclerView = root.findViewById(R.id.wrapped)
        rv.setHasFixedSize(true)
    }
    fun two(root: View) {
        val rv: RecyclerView = root.findViewById(R.id.fixed)
        rv.setHasFixedSize(true)
    }
    fun three(root: View, rv: RecyclerView) {
        rv.setHasFixedSize(true)
        root.findViewById<RecyclerView>(R.id.wrapped)
        root.findViewById<RecyclerView>(R.id.wrapped)
    }
    fun four(root: View, rv: RecyclerView) {
        rv.setHasFixedSize(false)
    }
}
