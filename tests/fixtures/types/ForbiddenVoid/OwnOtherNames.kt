package p.misc

fun <Void> f(v: Void) {}
class C<Void> {
    val v: Void? = null
    fun g(x: List<Void>) {}
}
enum class E {
    Void;
    fun f(v: Void?) {}
}
sealed class S {
    object Void : S()
    fun f(v: Void?) {}
}
class Outer {
    val Void: Int = 1
    fun Void() {}
    val x: Void? = null
}
