package cases

annotation class Ann(val s: String = """
    default
""")

class C {
    @Ann("""
        arg
    """)
    val a = """
        not trimmed
    """

    companion object {
        const val K = """
            const
        """
        @JvmStatic val J = """
            not const
        """
    }

    fun f(s: String = """
        default of a function
    """) = s

    val g get() = """
        getter
    """

    init {
        println("""
            in init
        """)
    }
}

fun forms(x: Int) {
    val a = """
        ${x}
    """.trimIndent()
    val b = """${"\n"}"""
    val c = """one line"""
    val d = """
    """.let { it }
    val e = """
    """.trimMargin("|")
    val f = """
    """.`trimIndent`()
    val g = """
    """!!.trimIndent()
    val h = """
    """ + """
    """.trimIndent()
    val i = $$"""
        multi dollar $$x
    """
    val j = $$"""
    """.trimIndent()
    val k = "${"""
    """}"
    val l = """
    """.trimIndent().length
    val m = """
    """::trimIndent
    val n = """
    """
        .trimIndent()
    val o = when (x) { 1 -> """
    """ else -> "" }
    val p = { """
    """ }
    val r = listOf("""
    """)
}

enum class En(val s: String) {
    A("""
        enum arg
    """),
}

fun ann(@Ann("""
    param ann
""") x: Int) = x

fun suppressed() {
    @Suppress("TrimMultilineRawString")
    val a = """
  x
"""
    val b = @Suppress("TrimMultilineRawString") """
  x
"""
    val é = "😀"; val c = """
  x
"""
}

fun quotes() {
    val a = """
    """"
    val b = """"
    """
    val c = """
        ${"nested " + """
            inner
        """}
    """.trimIndent()
}
