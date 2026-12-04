package cases

fun f1() {
    try {
    } catch (e: IllegalStateException) {
        throw e
    }
}

class A {
    private lateinit var e: Exception
    fun f() {
        try {
        } catch (e: IllegalStateException) {
            throw this.e
        }
    }
}

fun f2() {
    try {
    } catch (e: IllegalStateException) {
        throw e
        print("log")
    }
}

fun f3() {
    try {
    } catch (outer: IllegalStateException) {
        try {
        } catch (inner: IllegalStateException) {
            throw inner
        }
    }
}

fun f4() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalArgumentException(e)
    }
}

fun f5() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalArgumentException(e)
    } catch (f: Exception) {
        throw IllegalArgumentException("msg", f)
    }
}

fun f6() {
    try {
    } catch (e: IllegalStateException) {
        print(e)
    } catch (f: Exception) {
        print(f)
        throw IllegalArgumentException("msg", f)
    }
}

fun f7() {
    try {
    } catch (e: IllegalStateException) {
        print("log") // taking specific action before throwing the exception
        throw e
    }
    try {
    } catch (e: IllegalStateException) {
        print(e.message) // taking specific action before throwing the exception
        throw e
    }
}

fun f8() {
    try {
    } catch (e: IllegalStateException) {
        throw e
    } catch (e: Exception) {
        print(e)
    }
}

fun f9() {
    try {
    } catch (e: IllegalStateException) {
        throw e
    } catch (e: Exception) {
        print(e)
        throw e
    }
}

fun f10() {
    try {
    } finally {
    }
}

fun f11() {
    try {
    } catch (e: IllegalStateException) {
        print(e)
    } catch (e: Exception) {
        throw e
    }
}

fun f12() {
    try {
    } catch (e: IllegalStateException) {
        throw e
    } catch (e: Exception) {
        // some comment
        throw e
    }
}

fun f13() {
    try {
    } catch (a: IllegalStateException) {
        throw a
    } catch (b: IllegalArgumentException) {
        print(b)
    } catch (c: RuntimeException) {
        throw c
    } catch (d: Exception) {
        throw d
    } finally {
        print("done")
    }
}

fun f14(other: Exception) {
    try {
    } catch (e: IllegalStateException) {
        throw (e)
    }
    try {
    } catch (e: IllegalStateException) {
        throw other
    }
    try {
    } catch (`e`: IllegalStateException) {
        throw e
    }
    try {
    } catch (e: IllegalStateException) {
        throw `e`
    }
    try {
    } catch (e: IllegalStateException) {
        throw e.cause!!
    }
    try {
    } catch (e: IllegalStateException) {
        throw e as Exception
    }
    try {
    } catch (e: IllegalStateException) {
        /* a comment first */ throw e
    }
    try {
    } catch (e: IllegalStateException) {
        if (true) throw e
    }
    try {
    } catch (e: IllegalStateException) {
        run { throw e }
    }
    try {
    } catch (e: IllegalStateException) {
        ;
        throw e
    }
    try {
    } catch (e: IllegalStateException) {
        throw
            e
    }
    try {
    } catch (e: IllegalStateException) { throw e } catch (e: Exception) { throw e }
    val x = try {
        1
    } catch (e: IllegalStateException) {
        throw e
    }
}

fun f15() {
    try {
    } catch (outer: IllegalStateException) {
        throw outer
        try {
        } catch (inner: IllegalStateException) {
            throw inner
        } catch (inner: Exception) {
            throw outer
        }
    }
    try {
        try {
        } catch (inner: IllegalStateException) {
            throw inner
        }
    } catch (e: Exception) {
        print(e)
    } finally {
        try {
        } catch (inner: IllegalStateException) {
            throw inner
        }
    }
}

fun f16() {
    try {
    } catch (e: IllegalStateException) {
        /** a doc comment is an element of the block, and the first */
        throw e
    }
    try {
    } catch (e: IllegalStateException) {
        // a line comment is not
        throw e
    }
    try {
    } catch (e: IllegalStateException) {
        throw e
        /** after */
    }
    try {
    } catch (e: IllegalStateException) {
        throw e
    } catch (e: IllegalArgumentException) { /** doc */ throw e } catch (e: Exception) {
        throw e
    }
    try {
    } catch (/** on the parameter */ e: IllegalStateException) {
        throw e
    }
    try {
    } catch (e: IllegalStateException) /** before the block */ {
        throw e
    }
}

@Suppress("RethrowCaughtException")
fun suppressed() {
    try {
    } catch (e: IllegalStateException) {
        throw e
    }
}
