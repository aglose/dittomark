package demo

fun util(a: Int): Int {
    try {
        return a / 1000
    } catch (e: Exception) {
    }
    return 0
}
