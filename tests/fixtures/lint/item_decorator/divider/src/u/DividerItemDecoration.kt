package android.support.v7.widget

class DividerItemDecoration : RecyclerView.ItemDecoration() {
    companion object {
        const val HORIZONTAL_LIST = 0
        const val VERTICAL_LIST = 1
    }
    class Nested {
        class DividerItemDecoration : RecyclerView.ItemDecoration() {
            val HORIZONTAL_LIST = 0
            val VERTICAL_LIST = 1
        }
    }
}
