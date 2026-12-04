package sample

annotation class Ann(val s: String)
@Target(AnnotationTarget.FIELD) annotation class FAnn(val s: String)
@Target(AnnotationTarget.TYPE) annotation class TAnn(val s: String)

open class Base(val s: String) { constructor() : this("") }

// UAST visits these twice.
class A(val p: String = "one two" +
    "Aone") : Base("one two" +
    "Atwo") { init { val x = "one two" +
    "Athree" } }
class B(val p: String) : Base("one two" +
    "Bone") { init { val x = "one two" +
    "Btwo" } }
fun lit() = object : Base("one two" +
    "Lone") {}
class P(val p: String = "one two" +
    "Pone", q: String = "one two" +
    "Ptwo")

// Annotation arguments.
@Ann("one two" +
    "Cone") val a1 = 1
@field:Ann("one two" +
    "Ctwo") val a2 = 1
@FAnn("one two" +
    "Cthree") val a3 = 1
@property:Ann("one two" +
    "Cfour") val a4 = 1
@get:Ann("one two" +
    "Cfive") val a5 = 1
class C {
    @Ann("one two" +
        "Csix") val m = 1
    @Ann("one two" +
        "Cseven") fun f() {}
    fun g(@Ann("one two" +
        "Ceight") p: Int) {}
}
class D(@Ann("one two" +
    "Done") val p: Int, @property:Ann("one two" +
    "Dtwo") val q: Int)
fun g(p: @TAnn("one two" +
    "Eone") String) {}
@Ann("one two" +
    "Etwo") class E
@Ann("one two" +
    "Ethree") typealias T = String

@JvmInline value class V(val i: Int) { init { val x = "one two" +
    "Vone" } }

// Raw strings and lone dollars.
val r1 = """one two""" +
    """Rone"""
val r2 = """x one$""" +
    "Rtwo"
val r3 = """a one two""" + """
Rthree"""
val r4 = "one two" + """$
Rfour"""

// Template entries with line breaks inside.
val t1 = "one two${
    "Tone"}"
val t2 = "one two${  // c
    "Ttwo"}"
val t3 = "${"one two"
}Tthree"

// Surrogates and other letters.
val u1 = "one 𝒜" +
    "Uone"
val u2 = "one two" +
    "𝒜Utwo"
val u3 = "one ǅ" +
    "ǅUthree"

// Comments and nesting.
val n1 = (("one two")) +
    (("None"))
val n2 = "one two" +
    // a comment
    "Ntwo"
val n3 = "one two" + /* a */ /* b
*/ "Nthree"
val n4 = "zero" + ("one two" +
    "Nfour")
val n5 = ("one two" + "x y z") +
    "Nfive"
val n6 = "one two" + (
    "Nsix" + "x")

fun f(x: Int) {
    val l = listOf(1).map { "one two" +
        "Fone" }
    when (x) {
        1 -> "one two" +
            "Ftwo"
        else -> {}
    }
    var s = ""
    s += "one two" +
        "Fthree"
}
