package app.d

import android.view.Gravity

// How many times lint reports a reference depends on how UAST shows the code around it:
// twice in a property parameter's default value, twice in `init` blocks and superclass
// call arguments of a class that gets a parameterless JVM constructor, never in a value
// class's `init` blocks and accessors.
fun u(x: Int) = x
open class Base(x: Int)
open class D1 protected constructor(a: Int = 1) { init { u(Gravity.LEFT) } }
class D2 internal constructor(a: Int = 1) { init { u(Gravity.LEFT) } }
class D3(a: Int = 1) { constructor() : this(2); init { u(Gravity.LEFT) } }
enum class D4(val v: Int = Gravity.LEFT) { X }
@JvmInline value class D5(val a: Int = Gravity.LEFT)
@JvmInline value class D6(val a: Int) { init { u(Gravity.LEFT) } }
@JvmInline value class D7(val a: Int) { val g get() = Gravity.RIGHT; fun h() = Gravity.LEFT }
interface D8 { class Nested(a: Int = 1) { init { u(Gravity.LEFT) } } }
class D9<T>(a: Int = 1) { init { u(Gravity.LEFT) } }
class D10(a: Int = 1) { companion object { init { u(Gravity.LEFT) } } }
open class D11(a: Int = 1) { init { u(Gravity.LEFT) } }
sealed class D12(val a: Int = Gravity.LEFT)
class D13 public constructor(a: Int = 1) { init { u(Gravity.LEFT) } }
data class D16(val a: Int = 1) : Base(Gravity.LEFT)
class D20(a: Int = 1) : Base(1) { init { run { u(Gravity.LEFT) } } }
class D22 @Deprecated("x") constructor(a: Int = 1) { init { u(Gravity.LEFT) } }
object Hold { class D23(a: Int = 1) { init { u(Gravity.LEFT) } } }
class D24(val a: Int = 1, vararg b: Int) { init { u(Gravity.LEFT) } }
class D26(val a: Int = 1) { val q = Gravity.LEFT.also { u(Gravity.RIGHT) } }
class D27(val f: Int = Gravity.LEFT + Gravity.RIGHT)
class D29(a: Int = 1) { init { u(Gravity.LEFT) } constructor(s: String) : this() }
class D30(private vararg val a: Int = intArrayOf(Gravity.LEFT))
class D31(a: Int = 1, b: Int = Gravity.RIGHT) { init { u(Gravity.LEFT) } }
class D32(a: Int = 1) { init { class Q(b: Int = 2) { init { u(Gravity.LEFT) } } } }
@JvmInline value class D33(val a: Int) { var h: Int get() = Gravity.LEFT; set(v) { u(Gravity.RIGHT) } }
inline class D34(val a: Int) { init { u(Gravity.LEFT) } }
