package ml

class Trailing {
    @Suppress("MaxLineLength")
    val a = 1 /* a block comment that starts here and
        runs on to a second line that is long enough to be reported */
    val b = 1 /* a block comment that starts here and
        runs on to a second line that is long enough to be reported */
    @Suppress("MaxLineLength")
    fun c() = 1 // a trailing line comment that is long enough
    @Suppress("MaxLineLength")
    fun d() {
    } /* trailing block after the body, long enough to be reported */
    fun e() {
    } /* trailing block after the body, long enough to be reported */
}

fun lambdas() {
    val f = { /** doc of a lambda parameter */ x: Int -> "a string that is long enough to be exempt maybe" }
    val g = {
        /** doc */
        x: Int -> "a string that is long enough to be exempt maybe or not"
    }
    for (/** d */ i in listOf("a string that is long enough to be exempt maybe")) {}
}

class Enum2 {
    enum class E {
        @Suppress("MaxLineLength")
        A, // a trailing comment of an enum entry that is long
        B, // a trailing comment of an enum entry that is long
    }
}

@Suppress("MaxLineLength")
typealias TA = Int // a trailing comment of a typealias that is long

typealias TB = Int /* a trailing comment of a typealias that is long
   and continues on a second line that is also long enough */

val s1 = "a short one" /* then a comment that is long enough */
val s2 = 1 + "a string at the end of a long line of code here"
val s3 =
    "a string on its own line that is long enough to be reported"
val s4 = listOf(
    "a string on its own line that is long enough to be reported",
    "a string on its own line that is long enough to be reported"
)
val s5 = """
raw text inside a raw string that is long enough to be reported
""" + "and a plain string after the raw string ends here, long"

@Suppress("MaxLineLength")
val s6 = 1 /*
 a long line inside a block comment that trails a property declaration
*/
val s7 = 1 /*
 a long line inside a block comment that trails a property declaration
*/
