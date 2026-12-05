package c14

fun main() {
    val a = '1'.digitToInt() + 1
    val b = true // false positive UnusedVariable on `b`
    val c = false
    when (a) {
        1 if b -> Unit
        2 -> if (c) Unit else Unit
    }
}
