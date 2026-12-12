// Issue 168: `actual` (and `expect`) as modifiers, plain declarations, and the soft keyword as a name.
package example

actual val count: Int = 2
actual fun run() {}
actual class Box actual constructor(val size: Int) {
    actual constructor() : this(0)
    actual override fun toString(): String = "Box"
}
actual typealias Alias = Box
actual public val a1 = 1
public actual val a2 = 2
actual internal fun f1() {}
internal actual fun f2() {}
actual inline fun f3() {}
inline actual fun f4() {}
actual data class D1(val x: Int)
data actual class D2(val x: Int)
@Suppress("unused") actual val a3 = 3
actual
val a4 = 4
expect val e1: Int
expect fun e2()
public expect class E3 {
    fun e4()
}
expect open class E5 expect constructor()

val plain = 1
fun plainFun() = 2
class Plain(val p: Int)
typealias PlainAlias = Plain

val actual = 3
fun actual(actual: Int): Int = actual + 1
class Holder(val actual: Int) {
    fun use(): Int = actual
}
fun locals(): Int {
    val actual = 4
    actual
    val b = 5
    actual.plus(b)
    actual; val c = 6
    return actual(actual) + c
}
fun calls() {
    actual.toString()
    val h = Holder(1).actual
    actual(h)
}
