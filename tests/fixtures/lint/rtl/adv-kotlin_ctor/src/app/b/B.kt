package app.b

import android.view.Gravity

// How many times lint reports a reference depends on how UAST shows the code around it:
// twice in a property parameter's default value, twice in `init` blocks and superclass
// call arguments of a class that gets a parameterless JVM constructor, never in a value
// class's `init` blocks and accessors.
fun u(x: Int) = x
open class Base(x: Int)
class B1(val a: Int) { init { u(Gravity.LEFT) } }
class B2(val a: Int, b: Int = Gravity.LEFT)
class B3(val a: Int) { val p = Gravity.LEFT }
class B4(private val a: Int) { init { u(Gravity.LEFT) } }
class B5(vararg val a: Int) { init { u(Gravity.LEFT) } }
class B6(val a: Int) { constructor(s: String) : this(Gravity.RIGHT) { u(Gravity.LEFT) } }
data class B7(val a: Int) { init { u(Gravity.LEFT) } }
@JvmInline value class B8(val a: Int) { init { u(Gravity.LEFT) } }
class B9(val a: Int) { init { listOf(1).map { u(Gravity.LEFT) } } }
class B10(val a: Int = Gravity.LEFT, val b: Int = Gravity.RIGHT)
enum class B11(val v: Int) { X(1); init { u(Gravity.LEFT) } }
object Outer { class B12(val a: Int = Gravity.LEFT) }
class B13 constructor(val a: Int) { init { u(Gravity.LEFT) } }
class B14(val a: Int) { fun f() = Gravity.LEFT }
interface I2 { val a: Int }
class B16(override val a: Int = Gravity.LEFT) : I2
sealed class B19(val a: Int) { init { u(Gravity.LEFT) } }
class B20(x: Int, y: Int = 2) { init { u(Gravity.LEFT) } }
class B22(@JvmField val a: Int = Gravity.LEFT)
class B23(val a: Int) { val q: Int get() = Gravity.LEFT }
class B24(val a: Int) { companion object { val c = Gravity.LEFT } }
class B25(val a: Int) { inner class In { init { u(Gravity.LEFT) } } }
class B26(val a: Int) {
    init {
        u(Gravity.LEFT)
    }
}
class B27(x: Int) { val a = x; init { u(Gravity.LEFT) } }
class B28() { init { u(Gravity.LEFT) } }
class B29(val a: Int = Gravity.LEFT) { val p = a }
class B30(val a: Int) : B19(Gravity.LEFT)
class B31(var a: Int) { init { u(Gravity.RIGHT) } }
class B32 private constructor(x: Int) { init { u(Gravity.LEFT) } }
class B33<T>(val a: T) { init { u(Gravity.LEFT) } }
