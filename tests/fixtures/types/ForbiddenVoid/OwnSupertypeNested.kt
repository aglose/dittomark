package p.superc

open class P {
    class Void
}
class Q : P() {
    fun f(v: Void?) {}
}
open class P2 : P()
class Q2 : P2() {
    fun f(v: Void?) {}
}
fun x() {
    object : P() {
        fun f(v: Void?) {}
    }
    class R : P() {
        fun f(v: Void?) {}
    }
}
interface I {
    class Void
}
interface J : I {
    fun f(v: Void?) {}
}
class K {
    companion object : P() {
        fun f(v: Void?) {}
    }
    fun g(v: Void?) {}
}
