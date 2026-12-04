package cases

fun main() {
    try {
        throw Throwable()
    } catch (e: ArrayIndexOutOfBoundsException) {
        throw Error()
    } catch (e: Error) {
        throw Exception()
    } catch (e: Exception) {
    } catch (e: IllegalMonitorStateException) {
    } catch (e: IndexOutOfBoundsException) {
        throw RuntimeException()
    } catch (e: Throwable) {
    } catch (e: RuntimeException) {
        throw NullPointerException()
    } catch (e: NullPointerException) {
    }
}

fun f() {
    try {
        throw Throwable()
    } catch (myIgnore: NullPointerException) {
        throw Error()
    }
}

class MyException : Exception()

fun names() {
    try {
    } catch (_: Exception) {
    }
    try {
    } catch (ignore: Exception) {
    }
    try {
    } catch (ignored: Exception) {
    }
    try {
    } catch (ignoreThis: Exception) {
    }
    try {
    } catch (expected: Exception) {
    }
    try {
    } catch (expectedException: Exception) {
    }
    try {
    } catch (Ignored: Exception) {
    }
    try {
    } catch (notIgnored: Exception) {
    }
    try {
    } catch (__: Exception) {
    }
    try {
    } catch (`ignore`: Exception) {
    }
    try {
    } catch (`_`: Exception) {
    }
    try {
    } catch (e_: Exception) {
    }
    try {
    } catch (unexpected: Exception) {
    }
}

fun types() {
    try {
    } catch (e: kotlin.Exception) {
    }
    try {
    } catch (e: java.lang.Exception) {
    }
    try {
    } catch (e: Exception?) {
    }
    try {
    } catch (e: `Exception`) {
    }
    try {
    } catch (e: MyException) {
    }
    try {
    } catch (e: IllegalStateException) {
    }
    try {
    } catch (e: exception) {
    }
    try {
    } catch (e:Exception) {
    }
    try {
    } catch (e : Exception ) {
    }
    try {
    } catch (
        e: Exception
    ) {
    }
    try {
    } catch (e: Exception,) {
    }
    try {
    } catch (@Suppress("x") e: Exception) {
    }
    try {
    } catch (/** doc */ e: Exception) {
    }
    try {
    } catch (/* comment */ e: Exception) {
    }
    try {
    } catch (
        // line comment
        e: Exception
    ) {
    }
    try {
    } catch (
        /**
         * A doc comment over several lines.
         */
        e: Exception
    ) {
    }
    try {
    } catch (e: (Exception)) {
    }
    try {
    } catch (e: @Anno Exception) {
    }
    val x = try { 1 } catch (e: Exception) { 2 } finally { }
    val y = try { 1 } catch (e: Throwable) { 2 } catch (e: Error) { 3 }
}

fun nested() {
    try {
    } catch (e: Exception) {
        try {
        } catch (e: RuntimeException) {
            listOf(1).forEach {
                try {
                } catch (t: Throwable) {
                }
            }
        }
    } finally {
        try {
        } catch (e: Error) {
        }
    }
}

@Suppress("TooGenericExceptionCaught")
fun suppressed() {
    try {
    } catch (e: Exception) {
    }
}

fun suppressedAtParameter() {
    try {
    } catch (@Suppress("TooGenericExceptionCaught") e: Exception) {
    }
}
