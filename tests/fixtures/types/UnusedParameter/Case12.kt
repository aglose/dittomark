package c12

fun function(used: Boolean) {
    val a = '1'.digitToInt() + 1
    val c = false
    when (a) {
        1 if used -> Unit
        2 -> if (c) Unit else Unit
    }
}
