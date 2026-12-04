package mo

annotation class Ann
annotation class B(val v: String)

open class Base {
    open fun f() {}
    protected open val p = 1
}

class A1(vararg private val xs: Int, private vararg val ys: Int)
class A2 @Ann internal constructor()
class A3 internal @Ann constructor()
fun interface F1 { fun f() }
public fun interface F2 { fun f() }
@Ann public data class D1(val x: Int)
data public class D2(val x: Int)
private @Ann data class D3(val x: Int)
data /* c */ private class D4(val x: Int)
data // c
private class D5(val x: Int)
@JvmInline value public class V1(val x: Int)
public inline value class V2(val x: Int)
value inline class V3(val x: Int)
class G<reified in T>
class G2<in @Ann T>
inline fun <reified T> g1() {}
fun g2(f: suspend () -> Unit, g: @Ann suspend () -> Unit) {}
fun g3(a: Array<out String>, b: Array<in String>) {}
inline fun g4(noinline a: () -> Unit, crossinline b: () -> Unit) {}
fun g5(crossinline vararg a: () -> Unit) {}
var v1: Int = 1
    set @Ann private
var v2: Int = 1
    private @Ann set
abstract class Abs {
    abstract protected fun a()
    protected abstract fun b()
    override public fun toString() = ""
    final override fun hashCode() = 1
    override final fun equals(other: Any?) = true
    lateinit private var l: String
    private lateinit var m: String
    companion private object
}
sealed public class S
enum public class En { X }
public enum class En2 { Y }
annotation public class An
class Outer {
    inner private class In1
    private inner class In2
    tailrec private fun t(): Int = t()
    suspend private fun s() {}
    operator public fun plus(o: Outer) = this
    infix public fun inf(o: Outer) = this
    external public fun ext()
    private external fun ext2()
}
expect public class Ex
public expect class Ex2
actual private class Ac
open public class Op
private const val C1 = 1
const private val C2 = 1
fun local() {
    abstract private class L
    data private class L2(val x: Int)
    val f = fun @Ann suspend () {}
}
fun <T> where1() where T : @Ann Any {}
@Ann
public
private class Twice
public public class Dup
private public class Two
class P(@param:Ann private val x: Int, vararg override val y: Int)
context(a: String) private public fun ctx() {}
