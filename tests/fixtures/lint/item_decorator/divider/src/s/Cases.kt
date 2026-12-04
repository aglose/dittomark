package s

import android.support.v7.widget.RecyclerView

class DividerItemDecoration : RecyclerView.ItemDecoration() {
    object Inner {
        const val HORIZONTAL_LIST = 0
        const val VERTICAL_LIST = 1
    }
}

class D2 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        val HORIZONTAL_LIST = 0
        val VERTICAL_LIST: Int get() = 1
        abstract val x: Int
    }
}
