package cases

fun String.customTrim() = this

val custom = """
Hello world!
""".customTrim()

val customFine = """
    Hello world!
""".customTrim()

val trimIndent = """
Hello world!
""".trimIndent()

val trimMargin = """
|Hello world!
""".trimMargin()

val notSurrounded = """Hello
world!""".customTrim()
