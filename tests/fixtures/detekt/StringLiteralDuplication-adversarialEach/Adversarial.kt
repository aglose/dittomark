@file:JvmName("in a file annotation")
@file:Suppress("unused", "UNUSED_PARAMETER")

package fixtures.stringliteralduplication.adversarial.each

// allowedDuplications is 0: every string that counts is reported where it first occurs, so
// each string here shows whether it is seen, and where it starts.

annotation class Ann(val v: String = "annotation default", val a: Array<String> = ["default in array"])
annotation class Wrap(val inner: Ann)

@Target(AnnotationTarget.TYPE, AnnotationTarget.EXPRESSION, AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.SOURCE)
annotation class OnType(val v: String = "x")

fun take(vararg a: Any?): Any? = a

// --- strings the lexer has to end in the right place

val q1 = "escaped \" quote"
val q2 = "ends with a backslash \\"
val q3 = "\\" + "after two backslashes"
val q4 = "\"" + "after an escaped quote"
val q5 = "dollar $ alone"
val q6 = "dollar at the end $"
val q7 = "$" + "after a dollar string"
val q8 = "${'$'}{not a template}"
val q9 = "brace } and { in a string"
val q10 = "${"}"}after a brace string"
val q11 = "${ take("in a template, not seen") } outer one"
val q12 = "l1 ${"l2 ${"l3 ${"l4"} c"} b"} a"
val q13 = "http://not.a.comment" // "in a line comment"
val q14 = "a /* not a comment */ b" /* "in a block comment" */
val q15 = '"'; val q16 = "after a quote character"
val q17 = '\''; val q18 = "after an apostrophe character"
val q19 = '\\'; val q20 = "after a backslash character"
val `quo"ted name` = "after a quote in a name"
val q21 = "$q1.length is not a call"
val q22 = "$`quo"ted name` a quoted reference"
val q23 = "${q1}${q2}"
val q24 = "$q1$q2$q3"
val q25 = "this ${this@Outer} label"

/** "in a doc comment" */
val q26 = "after a doc comment"

// --- raw strings

val r1 = """raw "quoted" text"""
val r2 = """"four quotes around""""
val r3 = """ends with two quotes"""""
val r4 = """\""" + "after a raw backslash"
val r5 = """$""" + "after a raw dollar"
val r6 = """${'$'}{raw literal}"""
val r7 = """raw ${"nested \" plain"} tail"""
val r8 = """raw ${"""nested raw"""} tail"""
val r9 = """
    several
    "lines"
    ${take("""
        nested, not seen
    """)}
"""
val r10 = """"""" + "after a raw quote"
val r11 = """""" + "after an empty raw string"
val r12 = """a""b"c""" + "after raw inner quotes"

// --- interpolation prefixes

val m1 = $$"multi $ {x} $x plain"
val m2 = $$"multi $${q1} template"
val m3 = $$"""multi raw $x $${q1} tail"""
val m4 = $$$"three $$x $$${q1} tail"
val m5 = $$"quote \" in multi" + "after a multi string"

// --- length is in UTF-16 units

val u1 = "äöü"
val u2 = "äöüßé"
val u3 = "日本語で"
val u4 = "日本語です"
val u5 = "😀😀"
val u6 = "😀😀b"
val u7 = "\n\n"
val u8 = "\n\n\n"
val u9 = "\u00e9"
val u10 = "$q1"
val u11 = "${q1}"
val u12 = "${q1}c"
val u13 = """



"""
val u14 = """


"""
val u15 = "four"
val u16 = "fives"
val u17 = $$"four"
val u18 = $$"""fou"""

// --- annotations: nothing inside one is seen

@Ann("on a class")
class Outer @Ann("on a constructor") constructor(
    @Ann("on a parameter") val p: Int,
    @param:Ann("with a use site") val q: Int = take("parameter default").hashCode(),
) {
    @Ann("on a property")
    @get:Ann("on a getter")
    val a = "property initializer"

    @[Ann("in a group") Suppress("unused")]
    val b = "after a group"

    @Wrap(Ann("in a nested annotation"))
    val c: @OnType("on a type") String = "after a type annotation"

    @Ann(v = "named", a = ["in an array", "in an array 2"])
    val d: List<@OnType("on a type argument") String> = listOf("in a call")

    @Ann("x" + "concatenated in an annotation")
    fun f(@Ann("on a function parameter") p: String = "function default"): @OnType("on a return type") String {
        @Ann("on a local") val l = "local initializer"
        @OnType("on an expression") take("in an annotated expression")
        val lambda = @OnType("on a lambda") { "in an annotated lambda" }
        val anonymous = @OnType("on an anonymous function") fun() = "in an annotated function"
        val literal = @OnType("on an object literal") object {
            val x = "in an annotated object"
        }
        take(@OnType("on an argument") "an annotated string")
        return@f "labelled return"
    }

    @Ann ("after a space")
    fun g() = "after a spaced annotation"

    val fn: @OnType (String) -> Unit = { "in a lambda" }
    val fn2: @OnType("with arguments") (String) -> Unit = { "in a lambda 2" }

    @Suppress("StringLiteralDuplication")
    val suppressed = "suppressed string"

    companion object {
        @JvmStatic
        @get:JvmName("getter name")
        val e = "in a companion"
    }
}

enum class E(val s: String) {
    @Ann("on an entry")
    A("entry argument"),
    B("entry argument 2") {
        override fun f() = "in an entry body"
    };

    open fun f() = "in an enum"
}

open class Base(val s: String)

class Derived : Base("super call argument") {
    constructor(i: Int) : this()
    constructor() : super("delegation argument")
}

class Delegated : CharSequence by "delegate string"

val whenCondition = when (q1) {
    "when condition" -> "when branch"
    in listOf("in range") -> 1
    else -> 2
}

val concatenated = "left side" + "right side"
val infix = "receiver" to "argument"
val index = mapOf("key string" to 1)["index string"]
val elvis = null ?: "elvis right"
val comparison = q1 == "compared"
val callOnString = "receiver string".length
val typeArgs = take<String>("generic call")
val inParens = (("parenthesized"))
val labeled = run label@{ "labeled lambda" }
val ifElse = if (q1 == "condition") "then branch" else "else branch"
val tryCatch = try { "try block" } catch (e: Exception) { "catch block" } finally { "finally block" }
