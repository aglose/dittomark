package app.a

import android.view.Gravity

// How many times lint reports a reference depends on how UAST shows the code around it:
// twice in a property parameter's default value, twice in `init` blocks and superclass
// call arguments of a class that gets a parameterless JVM constructor, never in a value
// class's `init` blocks and accessors.
fun u(x: Int) = x
open class Base(x: Int)
class A1(val a: Int = Gravity.LEFT)
class A2(a: Int = Gravity.LEFT)
class A3(var a: Int = Gravity.LEFT, b: Int = Gravity.RIGHT)
class A4 { val p = Gravity.LEFT }
class A5(x: Int) { val p = Gravity.LEFT }
class A6 { init { u(Gravity.LEFT) } }
class A7(x: Int) { init { u(Gravity.LEFT) } }
class A8 { constructor(x: Int = Gravity.LEFT) { u(Gravity.RIGHT) } }
class A9(x: Int) { constructor() : this(Gravity.LEFT) }
object O1 { init { u(Gravity.LEFT) } }
object O2 { val p = Gravity.LEFT }
class A10 { companion object { init { u(Gravity.LEFT) } } }
enum class E1(val v: Int) { X(Gravity.LEFT), Y(Gravity.RIGHT) }
data class D1(val a: Int = Gravity.LEFT)
class A11(val a: Int = Gravity.LEFT) { init { u(Gravity.RIGHT) }; init { u(Gravity.LEFT) } }
class A12 private constructor(val a: Int = Gravity.LEFT)
val anon = object { init { u(Gravity.LEFT) } }
class A13(x: Int) { val p = x + Gravity.LEFT; fun f() = Gravity.RIGHT }
class A14(val f: () -> Int = { Gravity.LEFT })
class A15 : Base(Gravity.LEFT)
abstract class A17 { init { u(Gravity.LEFT) } }
interface I1 { val p: Int get() = Gravity.LEFT }
class A18(val a: Int = Gravity.LEFT) { constructor(s: String) : this() }
fun local() { class L(val a: Int = Gravity.LEFT) { init { u(Gravity.RIGHT) } } }
annotation class An(val v: Int = Gravity.LEFT)
class A19 @JvmOverloads constructor(val a: Int = Gravity.LEFT)
