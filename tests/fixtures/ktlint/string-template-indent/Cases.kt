package cases

val a = """
    abc
    """.trimIndent()

val b =
    """
    abc
    """.trimIndent()

val c =
    """
        abc
            def
    """.trimIndent()

val d =
    """abc
    def""".trimIndent()

fun e(): String {
    return """
        abc
        """.trimIndent()
}

fun f()
= """
    abc
""".trimIndent()

fun g() = foo("""
    abc
""".trimIndent(), 1)

val h =
    """
	abc
    def
    """.trimIndent()

val i =
    """
    ${a}
    abc
    """.trimIndent() + "x"

val j =
    """
    abc
    """.trimIndent().length

val k = """
abc
""".trimIndent()

val l =
    """
      abc
    """.trimMargin()

val m =
    """

    abc

    """.trimIndent() // comment

class N {
    val o =
        """
        abc
    """.trimIndent()
}
