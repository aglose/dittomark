package cases

fun String.customTrim() = this
fun String.otherTrim() = this

val custom = """
Hello world!
""".customTrim()

val other = """
Hello world!
""".otherTrim()

val trimIndent = """
Hello world!
""".trimIndent()

val trimMargin = """
|Hello world!
""".trimMargin()

val none = """
Hello world!
"""

const val constant = """
Hello world!
"""
