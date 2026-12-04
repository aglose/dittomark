package fixtures.stringliteralduplication

class Duplication {
    var s1 = "lorem"
    fun f(s: String = "lorem") {
        s1.equals("lorem")
    }
}

// Two are allowed.
val two = "ipsum" + "ipsum" + "dolor"

// Strings in annotations do not count.
@Suppress("unused")
class A
@Suppress("unused")
class B
@Suppress("unused")
class C

@Deprecated(message = "annotated", replaceWith = ReplaceWith("annotated"))
val mixed1 = "annotated"
@Deprecated("annotated")
val mixed2 = "annotated"

// Strings of less than five characters do not count.
val short = "amet" + "amet" + "amet"
val five = "amets" + "amets" + "amets"
val empty = "" + "" + ""

// The length is in UTF-16 units: four letters, five letters, two emoji (4), two emoji and a letter (5).
val accents4 = "éééé" + "éééé" + "éééé"
val accents5 = "ééééé" + "ééééé" + "ééééé"
val emoji4 = "😀😀" + "😀😀" + "😀😀"
val emoji5 = "😀😀a" + "😀😀a" + "😀😀a"

// The content is compared as written: escapes and templates are text.
fun templates(x: Int) {
    println("value $x")
    println("value $x")
    println("value $x")
    println("value ${x}")
    println("line\n")
    println("line\n")
    println("line\n")
    println("tab\tbed")
    println("tab\tbed")
    println("tab	bed")
    println("aAb")
    println("aAb")
    println("aAb..")
}

// A string inside a template is not looked at.
fun nested(x: Int) {
    println("first ${g("nested")}")
    println("second ${g("nested")}")
    println("third ${g("nested")}")
    println("${g("inner")}")
    println("inner")
    println("inner")
}

fun g(s: String) = s

// A raw string has the same content as a plain one.
val raw1 = """rawly"""
val raw2 = "rawly"
val raw3 = """rawly"""

// Quotes inside a raw string, and more quotes around it.
val quotes1 = """"quoted""""
val quotes2 = """"quoted""""
val quotes3 = """"quoted""""

// One string, however many equal lines it has.
val multiline = """
    |
    |
    |
    """

val multiline1 = """
    same
    """
val multiline2 = """
    same
    """
val multiline3 = """
    same
    """

// An interpolation prefix is not part of the content: "abcd" is four long, and "prefix" is
// the same string with and without one.
val prefixed1 = $$"abcd"
val prefixed2 = $$"abcd"
val prefixed3 = $$"abcd"
val prefixedLong1 = $$"prefix"
val prefixedLong2 = $$"prefix"
val prefixedLong3 = "prefix"
val prefixedLong4 = "prefix"
val prefixedRaw1 = $$"""pre"""
val prefixedRaw2 = $$"""pre"""
val prefixedRaw3 = $$"""pre"""

// Where a string is does not matter: default arguments, when branches, constants, templates.
const val CONSTANT = "everywhere"
fun places(s: String = "everywhere"): String = when (s) {
    "everywhere" -> "x"
    else -> "y"
}

// Reported at the first one, wherever it is on the line.
fun first() { println("first-one"); println("other"); println("first-one"); println("first-one") }
