package p.vararg

fun a(vararg v: Void) {}
fun b(vararg v: Void?) {}
class C(vararg val v: Void)
class D {
    constructor(vararg v: Void)
}
fun e(vararg v: List<Void>) {}
fun f(vararg v: (Void) -> Void) {}
typealias A = Void
fun g(vararg v: A) {}
fun h(vararg v: java.lang.Void) {}
context(vararg a: Void)
fun i() {}
val j: (vararg x: Void) -> Unit = null!!
val k = { vararg x: Void -> }
val l = fun(vararg x: Void) {}
