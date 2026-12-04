package r

import android.support.v7.widget.RecyclerView

open class Base : RecyclerView.ItemDecoration()

class DividerItemDecoration : Base() {
    companion object {
        private val HORIZONTAL_LIST = 0
        @JvmField val VERTICAL_LIST = 1
    }
}

object Holder {
    class DividerItemDecoration : android.support.v7.widget.RecyclerView.ItemDecoration() {
        lateinit var HORIZONTAL_LIST: String
        var VERTICAL_LIST: Int = 1
            get() = field
    }
}

fun local() {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        val HORIZONTAL_LIST = 0
        val VERTICAL_LIST = 1
    }
}
