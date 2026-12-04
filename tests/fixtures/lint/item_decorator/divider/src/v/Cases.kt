package v

import android.support.v7.widget.*

class DividerItemDecoration : RecyclerView.ItemDecoration() {
    val HORIZONTAL_LIST = 0
    val VERTICAL_LIST = 1
    companion object Named { }
}

class X {
    class DividerItemDecoration : android.support.v7.widget.RecyclerView.ItemDecoration {
        constructor() : super()
        companion object Named {
            val HORIZONTAL_LIST = 0
            var VERTICAL_LIST = 1
        }
    }
}
