package cases

fun x1() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(e)
    }
}

fun x2() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalArgumentException(e)
    }
}

fun x3() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException()
    }
}

fun variants(other: Exception) {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException("message", e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(cause = e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(other)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(e.message)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException( e )
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException((e))
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException { e }
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(e) { }
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException<Int>(e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw (IllegalStateException(e))
    }
    try {
    } catch (e: IllegalStateException) {
        throw java.lang.IllegalStateException(e)
    }
    try {
    } catch (e: java.lang.IllegalStateException) {
        throw IllegalStateException(e)
    }
    try {
    } catch (e: java.lang.IllegalStateException) {
        throw java.lang.IllegalStateException(e)
    }
    try {
    } catch (`e`: IllegalStateException) {
        throw IllegalStateException(e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(`e`)
    }
    try {
    } catch (e: `IllegalStateException`) {
        throw `IllegalStateException`(e)
    }
    try {
    } catch (e: IllegalStateException) {
        IllegalStateException(e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(e).also { }
    }
    try {
    } catch (e: Foo<Bar>) {
        throw Foo<Bar>(e)
    }
    try {
    } catch (e: IllegalStateException?) {
        throw IllegalStateException(e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(*e)
    }
}

fun deeper(condition: Boolean) {
    try {
    } catch (e: IllegalStateException) {
        if (condition) {
            listOf(1).forEach { throw IllegalStateException(e) }
        }
        throw IllegalStateException(e)
    }
    try {
    } catch (e: IllegalStateException) {
        println(e)
        throw IllegalArgumentException(run { throw IllegalStateException(e) })
    } catch (e: IllegalArgumentException) {
        throw IllegalArgumentException(e)
    } finally {
        throw IllegalStateException(e)
    }
}

fun nested() {
    // A try/catch inside a catch clause is not visited.
    try {
    } catch (e: IllegalStateException) {
        try {
        } catch (inner: IllegalArgumentException) {
            throw IllegalArgumentException(inner)
        }
    }
    // The outer one finds a throw of the inner one that happens to match it.
    try {
    } catch (e: IllegalStateException) {
        try {
        } catch (e: IllegalStateException) {
            throw IllegalStateException(e)
        }
    }
    try {
        try {
        } catch (e: IllegalStateException) {
            throw IllegalStateException(e)
        }
    } catch (e: IllegalStateException) {
        println(e)
    } finally {
        try {
        } catch (e: IllegalStateException) {
            throw IllegalStateException(e)
        }
    }
    try {
    } catch (e: IllegalStateException) {
        val f = {
            try {
            } catch (x: IllegalArgumentException) {
                throw IllegalArgumentException(x)
            }
        }
    }
}

@Suppress("ThrowingNewInstanceOfSameException")
fun suppressed() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalStateException(e)
    }
}
