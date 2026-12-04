package ml3

fun f(
    /** a doc comment of a parameter that is long enough */
    @Suppress("MaxLineLength") a: Int,
    // a plain comment above a parameter that is long enough
    @Suppress("MaxLineLength") b: Int,
) {
    /** a doc comment of a local variable that is long enough */
    @Suppress("MaxLineLength") val c = 1
    // a plain comment above a local variable that is long enough
    @Suppress("MaxLineLength") val d = 1
    // a plain comment above a local function that is long enough
    @Suppress("MaxLineLength") fun e() = 1
    val g = listOf(1) /* a comment after a local, long enough */
    @Suppress("MaxLineLength")
    val h = listOf(1) /* a comment after a local, long enough */
    val lam = { /** doc in a lambda that is long enough to report */ x: Int -> x }
    @Suppress("MaxLineLength") val i = when (a) {
        1 -> "a string in a when branch that is long enough"
        else -> "a string in a when branch that is long enough"
    }
    val j = "start ${
        "an inner string inside a template that is long enough"
    } end"
    val k = """
        |${"a nested string in a raw string that is long enough"}
    """.trimMargin()
    val l = foo(
        "an argument string that is long enough to be reported",
        1)
    val m = foo("x",
        "an argument string that is long enough to be reported")
}

@Suppress("MaxLineLength")
class S(
    val p: String = "a default value string that is long enough"
) {
    @Deprecated("a deprecation message string that is long enough")
    fun q() {}
}

class T {
    @Deprecated("a deprecation message string that is long enough")
    fun q() {}
    @Deprecated(
        "a deprecation message string that is long enough"
    )
    fun r() {}
    val s: String
        get() = "a getter string that is long enough to be reported"
    @Suppress("MaxLineLength")
    val t: String
        get() = "a getter string that is long enough to be reported" + 1
    val u: String
        @Suppress("MaxLineLength")
        get() = "a getter string that is long enough to be reported" + 1
}

fun foo(vararg a: Any) = a
