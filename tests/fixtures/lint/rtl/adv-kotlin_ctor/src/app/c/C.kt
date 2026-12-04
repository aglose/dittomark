package app.c

import android.view.Gravity

// How many times lint reports a reference depends on how UAST shows the code around it:
// twice in a property parameter's default value, twice in `init` blocks and superclass
// call arguments of a class that gets a parameterless JVM constructor, never in a value
// class's `init` blocks and accessors.
fun u(x: Int) = x
open class Base(x: Int)
class C1(val a: Int = Gravity.LEFT, x: Int)
class C2(a: Int = 1) { init { u(Gravity.LEFT) } }
class C3(val a: Int = 1) { val p = Gravity.LEFT }
class C4(a: Int = 1, b: Int = 2) { init { u(Gravity.LEFT) } }
class C5(a: Int = 1) { constructor(s: String) : this() { u(Gravity.LEFT) } }
class C6(a: Int = 1) { init { u(Gravity.LEFT) }; init { u(Gravity.RIGHT) } }
class C7 private constructor(a: Int = 1) { init { u(Gravity.LEFT) } }
class C8(vararg a: Int) { init { u(Gravity.LEFT) } }
data class C9(val a: Int = 1) { init { u(Gravity.LEFT) } }
enum class C10(val v: Int = 1) { X; init { u(Gravity.LEFT) } }
class C13(a: Int = 1) : Base(Gravity.LEFT)
class C14 @JvmOverloads constructor(a: Int = 1, b: Int = 2) { init { u(Gravity.LEFT) } }
class Out { inner class C15(a: Int = 1) { init { u(Gravity.LEFT) } } }
object Obj { class C17(a: Int = 1) { init { u(Gravity.LEFT) } } }
@JvmInline value class C18(val a: Int = 1) { fun f() = Gravity.LEFT }
@JvmInline value class C18b(val a: Int) { fun f() = Gravity.LEFT; val g get() = Gravity.RIGHT }
class C20(val a: Int = Gravity.LEFT, val b: Int)
class C21(a: Int = Gravity.LEFT) : Base(a)
class C22(a: Int = 1) { val p = Gravity.LEFT; fun f() = Gravity.RIGHT }
class C23(a: Int = 1) { init { val x = object { val y = Gravity.LEFT } } }
abstract class C24(a: Int = 1) { init { u(Gravity.LEFT) } }
sealed class C25(a: Int = 1) { init { u(Gravity.LEFT) } }
class C26(a: Int = 1) : Base(Gravity.RIGHT) { init { u(Gravity.LEFT) } }
class C27(a: Int = 1) { constructor(s: Int, t: Int) : this(Gravity.LEFT) }
class C28 constructor() { init { u(Gravity.LEFT) } }
class C29(a: Int = 1, val b: Int = Gravity.RIGHT) { init { u(Gravity.LEFT) } }
annotation class C30(val v: Int = 1)
class C31(val a: Int = 1) { init { u(Gravity.LEFT) } }
