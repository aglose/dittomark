package p

open class Base(val s: String) { constructor() : this("") }
class A(val p: String = "a1‮") : Base("a2‮") { init { "a3‮" } }
class B(val p: String) : Base("b2‮") { init { "b3‮" } }
class C : Base("c2‮") { init { "c3‮" } }
class D() : Base("d2‮") { init { "d3‮" } }
class E { init { "e3‮" } }
class F : Base {
    constructor() : super("f1‮")
    constructor(i: Int) : super("f2‮")
    init { "f3‮" }
}
class G @JvmOverloads constructor(a: String = "g1‮", b: String = "g2‮") { init { "g3‮" } }
object O : Base("o2‮") { init { "o3‮" } }
class H private constructor(val p: String = "h1‮") { init { "h3‮" } }
data class J(val p: String = "j1‮", val q: Int = 0)
class K(val p: String = "k1‮", val q: Int) { init { "k3‮" } }
class L(val p: String = "l1‮") {
    constructor(i: Int) : this("l2‮")
    val x = "l4‮"
}
enum class M(val v: String = "m1‮") { X, Y("m2‮") }
class N { companion object { init { "n3‮" } } }
fun t() { class Local(val p: String = "t1‮") ; val o = object : Base("t2‮") { init { "t3‮" } } }
class P(val p: String = "p1‮") : Base() { val x = "p4‮" }
