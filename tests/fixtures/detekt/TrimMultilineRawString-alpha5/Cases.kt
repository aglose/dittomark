package cases

fun String.customTrim() = this

val withoutTrim = """
Hello world!
"""

val multiDollar = $$"""
Hello world!
"""

val singleDollar = $"""
Hello world!
"""

val customTrim = """
Hello world!
""".customTrim()

val withLength = """
Hello world!
""".length

val trimIndent = """
Hello world!
""".trimIndent()

val trimMargin = """
|Hello world!
""".trimMargin()

val trimMarginWithParameter = """
>Hello world!
""".trimMargin(">")

val oneLine = """Hello world!"""

val notRaw = "Hello world!"

val notRawMultiline = "Hello ${
    "cruel"
} world!"

val rawWithTemplateOnly = """Hello ${
    "cruel"
} world!"""

val rawWithTemplateAndBreak = """Hello ${
    "cruel"
} world!
"""

val nestedRaw = """Hello ${
    """
    cruel
    """
} world!"""

object O {
    const val s =
        """
            Given something
            When something
            Then something
        """

    const val parenthesized = ("""
        Given
    """)

    const val concatenated = """
        Given
    """ + "x"

    val notConst =
        """
            Given something
        """

    const val trimmedConst = """
        Given
    """.trimIndent()

    @JvmField
    val annotatedNotConst = """
        Given
    """
}

annotation class DisplayName(val s: String, val t: Array<String> = [])

@DisplayName(
    """
        Given something
        When something
        Then something
    """
)
class Foo

@DisplayName(
    s = """
        named
    """
)
class Foo2

@DisplayName(
    ("""
        parenthesized
    """)
)
class Foo3

@DisplayName(
    "a" + """
        concatenated
    """
)
class Foo4

@DisplayName(
    s = "a",
    t = ["""
        in a collection literal
    """]
)
class Foo5

@DisplayName(
    s = "a",
    t = arrayOf("""
        in a call inside an annotation
    """)
)
class Foo6

class Foo7 {
    @field:DisplayName("""
        use-site target
    """)
    val x = 1

    @get:[DisplayName("""
        in an annotation list
    """)]
    val y = 1
}

annotation class WithDefault(
    val s: String =
        """
            Given something
            When something
            Then something
        """,
    val parenthesized: String = ("""
        Given
    """),
)

fun foo(s: String) {}
val bar = foo(
    """
        Given something
        When something
        Then something
    """
)

class WithConstructor(
    val s: String =
        """
            Given something
            When something
            Then something
        """
)

class WithSecondary {
    constructor(s: String = """
        secondary
    """)
}

fun function(s: String = """
    default of a function parameter
""") {
    val local = """
        local
    """
    val lambda = { p: String ->
        """
        in lambda
        """
    }
    val elvis = null ?: """
        elvis
    """
    val safe = """
        safe
    """?.trimIndent()
    val safeOther = """
        safe
    """?.length
    val parenthesized = ("""
        parenthesized
    """).trimIndent()
    val chained = """
        chained
    """.trimIndent().trimMargin()
    val other = """
        other
    """.replace("a", "b").trimIndent()
    val property = """
        property
    """.trimIndent
    val reference = """
        reference
    """::trimIndent
    val infix = """
        infix
    """ trimIndent ""
    val template = "${"""
        in a template
    """}"
    val trimmedInTemplate = "${"""
        in a template
    """.trimIndent()}"
    val backticks = """
        backticks
    """.`trimIndent`()
    val spaced = """
        spaced
    """ . trimMargin ( )
    val onNextLine = """
        next line
    """
        .trimIndent()
    val typeArguments = """
        type arguments
    """.trimIndent<String>()
    val trailingLambda = """
        trailing lambda
    """.trimIndent { }
    val empty = """
"""
    val blankLines = """


"""
    val quotesInside = """
        "quoted" ""twice""
    """
    val dollar = """
        $ ${'$'} $local
    """
    val crInContent = """a
b"""
}

@Suppress("TrimMultilineRawString")
val suppressed = """
    suppressed
"""
