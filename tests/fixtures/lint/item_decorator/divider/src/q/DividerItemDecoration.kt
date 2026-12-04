package q

import android.support.v7.widget.RecyclerView.ItemDecoration

/** Doc */
class DividerItemDecoration(val HORIZONTAL_LIST: Int) : ItemDecoration() {
    val VERTICAL_LIST = 1
}

class Other {
    class DividerItemDecoration : ItemDecoration() {
        val HORIZONTAL_LIST get() = 0
        val VERTICAL_LIST = 1
    }
    inner class X {
        val o = object : ItemDecoration() {}
    }
}
