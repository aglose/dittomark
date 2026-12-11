package p

fun tryOneLine(f: () -> Unit) {
    try {
        f()
    } catch (e: Exception) {
        f()
    } finally {
        f()
    }
}

fun tryEmptyFinally(f: () -> Unit) {
    try {
        f()
    } finally {
    }
}

fun tryEmptyTry(f: () -> Unit) {
    try {
    } catch (e: Exception) {
        f()
    }
}

fun tryEmptyCatch(f: () -> Unit) {
    try {
        f()
    } catch (_: IllegalStateException) {
    } catch (_: Exception) {
    }
}

fun tryComments(f: () -> Unit) {
    try {
        // a
    } catch (e: Exception) {
        // b
    } finally {
        // c
        f() // d
    }
}

fun tryClauses(f: () -> Unit) {
    try {
        f()
    } catch (e: IllegalStateException) {
        f()
    } catch (e: Exception) {
        f()
    } finally {
        f()
    }
}

fun tryNested(f: () -> Unit): Int =
    try {
        try {
            1
        } finally {
        }
    } catch (e: Exception) {
        2
    }
