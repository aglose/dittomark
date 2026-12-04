@file:Suppress(*arrayOf("A"))
package p

annotation class Ann(vararg val value: String = arrayOf())
annotation class Ints(val value: IntArray = intArrayOf(1), val b: Array<String> = kotlin.arrayOf("x"))

class X @Ann(*arrayOf("a")) constructor(@Ann(*arrayOf("p")) val p: Int)

@Ann(value = *arrayOf("a"))
@Ints(intArrayOf(), b = arrayOf<String>("y"))
class Y {
    @Ann(*arrayOf("m")) fun m(@Ann(*arrayOf("q")) q: Int) {}
    val l = { @Ann(*arrayOf("lam")) x: Int -> x }
    val t: List<@Ann(*arrayOf("t")) String> = emptyList()
    fun e() = @Ann(*arrayOf("e")) 1
    fun local() {
        annotation class Local(val a: Array<String> = arrayOf("z"), val c: CharArray = charArrayOf(), val u: UIntArray = uintArrayOf())
        @Ann(* /* c */ arrayOf("c")) val z = 1
    }
}

@[Ann(*arrayOf("bracket")) Ints(longArrayOf())]
typealias TA = Int

enum class E(val v: Int) {
    @Ann(*arrayOf("entry")) A(1) {
        @Ann(*arrayOf("inEntry")) fun f() {}
    };
}

annotation class Paren(val a: Array<String> = (arrayOf("x")), val b: Array<String> = emptyArray(), val c: Array<String> = arrayOf/*c*/("q"))

@Ann(*(arrayOf("paren")))
@Ann(*arrayOf<String>())
@Ann(*ArrayOf("Up"))
@Ann(*arrayof("low"))
fun g() {}
