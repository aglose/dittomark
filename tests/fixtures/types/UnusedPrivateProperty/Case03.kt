package c3

class Test {
    private val used = true

    fun use() {
        val a = '1'.digitToInt() + 1
        val c = false
        when (a) {
            1 if used -> Unit
            2      -> if (c) Unit else Unit
        }
    }
}
