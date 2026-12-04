package cases

fun x1() {
    try {
    } finally {
        if (1 == 1) {
            throw IllegalArgumentException()
        }
    }
}

fun x2() {
    try {
    } finally {
        throw IllegalArgumentException()
    }
}

fun x3() {
    try {
    } finally {
        println()
    }
}

fun x4(e: Exception) {
    try {
        throw e
    } catch (e: Exception) {
        throw e
    } finally {
        listOf(1).forEach { throw IllegalStateException() }
        val f = fun() { throw IllegalStateException() }
        val o = object {
            fun g() {
                throw IllegalStateException()
            }
        }
        throw IllegalStateException(run { throw IllegalArgumentException() })
    }
}

fun x5() {
    try {
    } finally {
        try {
            throw IllegalStateException("in the try of a nested one")
        } catch (e: Exception) {
            throw e
        } finally {
            throw IllegalStateException("in the finally of a nested one")
            try {
            } finally {
                throw IllegalStateException("two deep")
            }
        }
    }
}

fun x6() {
    try {
        try {
        } finally {
            throw IllegalStateException("a finally in a try")
        }
    } catch (e: Exception) {
        try {
        } finally {
            throw IllegalStateException("a finally in a catch")
        }
    }
}

fun x7() {
    val x = try {
        1
    } finally {
        2 ?: throw IllegalStateException()
    }
}

@Suppress("ThrowingExceptionFromFinally")
fun suppressed() {
    try {
    } finally {
        throw IllegalArgumentException()
    }
}

fun suppressedInside() {
    try {
    } finally {
        @Suppress("ThrowingExceptionFromFinally")
        val f = { throw IllegalArgumentException() }
        throw IllegalArgumentException()
    }
}
