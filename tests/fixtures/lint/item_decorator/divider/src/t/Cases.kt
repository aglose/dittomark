package t

import android.support.v7.widget.RecyclerView

object DividerItemDecoration : RecyclerView.ItemDecoration() {
    val HORIZONTAL_LIST = 0
    val VERTICAL_LIST = 1
}

class W1 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        val HORIZONTAL_LIST by lazy { 0 }
        val VERTICAL_LIST = 1
    }
}
class W2 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        var HORIZONTAL_LIST: Int
            get() = 0
            private set
        val VERTICAL_LIST: Int
        init { VERTICAL_LIST = 1 }
    }
}
class W3 {
    abstract class DividerItemDecoration : RecyclerView.ItemDecoration() {
        abstract val HORIZONTAL_LIST: Int
        val VERTICAL_LIST = 1
    }
}
class W4 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        val Int.HORIZONTAL_LIST: Int get() = 0
        val VERTICAL_LIST = 1
    }
}
class W5 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        var HORIZONTAL_LIST: Int = 0
            get() { return field }
            set(v) { field = v }
        val VERTICAL_LIST: Int = 1
            get() = field + 1
    }
}
class W6 {
    class DividerItemDecoration(HORIZONTAL_LIST: Int) : RecyclerView.ItemDecoration() {
        val VERTICAL_LIST = HORIZONTAL_LIST
    }
}
class W7 {
    class DividerItemDecoration : RecyclerView.ItemDecoration() {
        var HORIZONTAL_LIST: Int
            get() = 0
            set(v) {}
        val VERTICAL_LIST = 1
    }
}
class W8 {
    class DividerItemDecoration : androidx.recyclerview.widget.RecyclerView.ItemDecoration() {
        val HORIZONTAL_LIST = 0
        val VERTICAL_LIST = 1
    }
}
class W9 {
    companion object DividerItemDecoration : RecyclerView.ItemDecoration() {
        val HORIZONTAL_LIST = 0
        val VERTICAL_LIST = 1
    }
}
