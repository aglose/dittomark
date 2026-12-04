package cases

// Issue 45: a short template entry and a named argument hold a name reference.
fun swallow() {
    try {
        println()
    } catch (e: IllegalStateException) {
        println("failed: $e")
    }
    try {
        println()
    } catch (e: IllegalArgumentException) {
        take(e = 1)
    }
}

fun take(e: Int) = e
