@file:Suppress("pair in annotations", "unused")

package fixtures.stringliteralduplication.adversarial.pairs

// allowedDuplications is 1 and no length is too short: two equal strings are reported at the
// first. Each line or group below is one question: are these the same string?

annotation class Ann(val v: String)

fun take(vararg a: Any?): Any? = a

val x = 1

// The same content in different quotes and with different prefixes.
val quotes = take("plain and raw", """plain and raw""")
val prefix1 = take($$"prefix and none", "prefix and none")
val prefix2 = take($$"""prefix raw and none""", "prefix raw and none")
val prefix3 = take($$"two and three", $$$"two and three")
val prefixTemplate = take($$"one $$x", $$$"one $$x")

// Escapes and templates are compared as written.
val escape1 = take("line\nbreak", """line\nbreak""")
val escape2 = take("tab\there", "tab	here")
val escape3 = take("unicode \u0041", "unicode A")
val escape4 = take("quote \" here", """quote \" here""")
val template1 = take("value $x.", "value ${x}.")
val template2 = take("spaced ${x}", "spaced ${ x }")
val template3 = take("same ${x + 1} template", "same ${x + 1} template")
val template4 = take("nested ${"inner pair"}", "inner pair")
val template5 = take("${"inner twice"} a", "${"inner twice"} b")
val template6 = take("${take("deep ${"deepest"}")}", "deep ${"deepest"}", "deepest")
val dollar = take("price $", "price $")

// Case, width and normalisation.
val case = take("Case", "case")
val composed = take("é composed", "é composed")
val width = take("wide a", "wide ａ")
val trailing = take("trailing ", "trailing")

// Short strings.
val empty = take("", "", """""", "")
val blank = take(" ", " ")
val one = take("a", """a""", "b")
val emptyTemplate = take("$x", "$x")

// Several lines.
val lines1 = """
    indented
    """
val lines2 = """
    indented
    """
val lines3 = """
    indented
  """
val lines4 = """
	indented
	"""
val lines5 = """
	indented
	"""

// Annotations: neither occurrence in one counts.
@Ann("pair in annotations")
val annotated1 = 1

@Ann("once outside")
val annotated2 = "once outside"

@Ann("twice outside")
val annotated3 = take("twice outside", "twice outside")

// The finding is at the first occurrence: only a suppression there hides it.
@Suppress("StringLiteralDuplication")
val suppressedFirst = "suppressed at the first"
val suppressedFirst2 = "suppressed at the first"

val suppressedSecond = "suppressed at the second"
@Suppress("StringLiteralDuplication")
val suppressedSecond2 = "suppressed at the second"

class Scope {
    val inClass = "across scopes"

    companion object {
        const val IN_COMPANION = "across scopes"
    }
}

fun defaults(a: String = "in defaults", b: String = "in defaults") = a + b

val threeTimes = take("three times", "three times", "three times")
