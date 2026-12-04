@file:JvmName("""
    file annotation
""")
@file:Suppress(names = ["""
    in an array
"""])

package cases

annotation class Ann(vararg val v: String = ["""
    in a collection literal default
"""], val f: String = """
    plain default
""", val g: String = """
    concatenated default
""" + "x")

annotation class Nested(val a: Ann = Ann("""
    nested annotation call in a default
"""))

enum class E(val s: String) {
    A("""
        enum entry argument
    """),

    @Ann("""
        annotation on an enum entry
    """)
    B("b"),
}

open class Base(val s: String)

class Derived : Base("""
    super call argument
""") {
    constructor(i: Int) : this()

    val delegated by lazy {
        """
        in a delegate
        """
    }

    val withGetter: String
        get() = """
            getter
        """

    var mutable: String = """
        mutable
    """

    private val typed: String = """
        typed
    """

    companion object {
        private const val PRIVATE_CONST: String = """
            private const
        """

        @JvmStatic
        @Ann("""
            annotation on a function
        """)
        fun f(@Ann("""
            annotation on a parameter
        """) x: Int, y: @Ann("""
            annotation on a type
        """) Int) {
            @Ann("""
                annotation on a local
            """)
            val local = 1
            val annotatedExpression = @Ann("""
                annotation on an expression
            """) local
            val (a, b) = """
                destructuring
            """ to 1
            val spread = Ann(*arrayOf("""
                spread
            """))
            val lambda = @Ann("""
                annotation on a lambda
            """) { 1 }
        }
    }
}

@Ann(v = ["""
    named, in an array
"""], f = """
    named
""" + "x")
class Annotated

@Ann(*["""
    spread in an annotation
"""])
class Annotated2

@Ann(Ann("""
    annotation call inside an annotation
""").toString())
class Annotated3

@Nested(Ann("""
    annotation instance inside an annotation
"""))
class Annotated4

@[Ann("""
    annotation list
""") Suppress("x")]
class Annotated5

const val TOP = """
    top
"""

const val TOP_TYPED: String =
    """
    top typed
    """

val shapes = listOf(
    """
        a
    """.trimIndent(),
    """
        b
    """,
)

fun whenBranch(x: Int) = when (x) {
    1 -> """
        one
    """
    else -> """
        other
    """.trimMargin()
}

// --- indentation ---

class Deep {
	val tabbed = """
	    mixed tab and spaces
	""".trimIndent()

	val tabbedRight = """
	    exactly
	""".trimIndent()

    fun f() {
        g("""
            fine
        """.trimIndent(), """
            fine too
        """.trimIndent())
        g(
            first = """
                fine
            """.trimIndent(),
            second = """
              under
                """.trimIndent(),
        )
        val chained = """
            chained
        """.trimIndent().lines().joinToString("") { """
            nested
          """.trimMargin() }
        val single = """ single line with a break in a template ${
            1
        } """.trimIndent()
        val onlyTemplate = """
            ${
            1
            }
        """.trimIndent()
    }

    fun g(first: String, second: String) {}
}
