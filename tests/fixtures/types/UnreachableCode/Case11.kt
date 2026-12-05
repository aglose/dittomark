package c11

fun test(): Int {
    try {
        return 1
    } catch (e: Exception) {
        throw e
    }
    return 0
}
