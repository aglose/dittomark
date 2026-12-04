package p

annotation class Ann(val v: String = "adef‮")
@Target(AnnotationTarget.FIELD)
annotation class FieldAnn(val v: String)

open class Base(val s: String)
enum class E(val v: String) {
    @Ann("enumann‮") A("enumarg‮"),
    B("b")
}
class Qux(@Ann("ctorparam‮") val p: String = "pdef‮") : Base("super‮") {
    constructor(i: Int) : this("deleg‮")
    init { println("init‮") }
    @Ann("prop‮") val p1 = 1
    @field:Ann("field‮") val p2 = 1
    @get:Ann("get‮") val p3 = 1
    @property:Ann("property‮") val p5 = 1
    val p6: Int @Ann("acc‮") get() = 1
    val p7 by lazy { "lazy‮" }
    @Ann("noback‮") val p8: Int get() = 2
    fun f(x: String = "fdef‮") = "expr‮"
    val p9 = object { val o = "obj‮" }
    @Ann("fun‮") fun h() {}
    val lam = @Ann("lamann‮") { "lam‮" }
}
@Ann("top‮") val topProp = 1
const val C = "const‮"
@Ann("typealias‮") typealias TA = String
interface I { @Ann("abs‮") val a: Int }
