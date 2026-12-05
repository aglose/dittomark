package own.decl

import kotlin.reflect.KProperty

class Box(val v: Int)

operator fun Box.rem(o: Box) = Box(v % o.v)
operator fun Box.remAssign(o: Box) {}
operator fun Box.next(): Int = v
operator fun Box.hasNext(): Boolean = false
operator fun Box.iterator(): Box = this
operator fun Box.contains(o: Int) = o == v
operator fun Box.invoke() = v
operator fun Box.plusAssign(o: Int) {}
operator fun Box.getValue(thisRef: Any?, p: KProperty<*>) = v
operator fun Box.setValue(thisRef: Any?, p: KProperty<*>, value: Int) {}
operator fun Box.provideDelegate(thisRef: Any?, p: KProperty<*>) = this
operator fun Box.component1() = v
operator fun Box.unaryMinus() = Box(-v)
infix fun Box.with(o: Box) = Box(v + o.v)

fun Box.ext() = v
val Box.extProp: Int get() = v
fun Box.memberLike() = 1
val Box.v2: Int get() = v

class Holder {
    fun memberLike() = 2
    val v2: Int = 3
}

fun topFun() = 1
fun topFun2(i: Int) = i
val topVal = 2
fun shadowed() = 3
val shadowedVal = 4
fun named() = 5
fun templ() = 6
fun refd() = 7

class Documented
class SeeTarget
class ThrowsTarget : Exception()
class LinkTarget
class FreeDocTarget
class PropDocTarget
class ParamDocTarget
class LocalDocTarget

object Obj {
    fun foo() = 1
    val prop = 2
}

object Other {
    fun foo() = 3
    val prop = 4
}

open class Base {
    fun inherited() = 1
}

object Child : Base()

class WithCompanion {
    companion object {
        fun create() = WithCompanion()
        val CONST = 1
    }
}

class WithNamedCompanion {
    companion object Factory {
        fun make() = 1
    }
}

enum class Color { RED, GREEN }

class Outer {
    class Nested
    object NestedObj
}

typealias Alias = Box

annotation class Marker

class Generic
