package cases

fun regexTesting() {
    try {
    } catch (foo: Exception) {
    }
}

fun nestedCatch() {
    try {
    } catch (ignore: Exception) {
        try {
        } catch (e: Exception) {
        }
    }
}

fun ignoredOrExpected() {
    try {
    } catch (ignore: IllegalArgumentException) {
    } catch (expected: Exception) {
    }
}

fun names() {
    try {
        println()
    } catch (ignored: Exception) {
    } catch (ignoreThis: Exception) {
    } catch (expectedFailure: Exception) {
    } catch (_: Exception) {
    } catch (`ignore`: Exception) {
    } catch (`expected by me`: Exception) {
    } catch (notIgnored: Exception) {
    } catch (Ignore: Exception) {
    } catch (__: Exception) {
    } catch (xignore: Exception) {
    } catch (bar: Exception) {
    } catch (barbar: Exception) {
    } catch (fooo: Exception) {
    }
}

fun bodies() {
    try {
        println()
    } catch (e: Exception) {
        // no-op
    } catch (e: Exception) {
        /* no-op */
    } catch (e: Exception) {
        /** no-op */
    } catch (e: Exception) {
        println()
    } catch (e: Exception) { ; }
    catch (e: Exception) {}
    catch (e: Exception)
    {

    }
    catch (e: Exception) { } // trailing
    catch (e: Exception) /* before */ { }
}

fun asExpression(): Int = try { 1 } catch (e: Exception) { } finally { }

val inLambda = { try { println() } catch (e: Exception) {} }

class InClass {
    val p = try { 1 } catch (e: Throwable) {}

    init {
        try { println() } catch (e: Throwable) {
        }
    }

    fun typed() {
        try { println() } catch (e: java.io.IOException) {} catch (@Suppress("x") e: Exception) {}
    }
}
