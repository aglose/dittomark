// Types around a `Void` that a local class makes wrong, and aliases of `Void` reached by a name.
package own.shadow

import java.lang.Void as Nothingness

typealias Nada = Void
typealias Zilch = Nada

val a: Zilch? = null
val b: Nothingness? = null
val c: List<Nada>? = null

fun f() {
    class Pair<A>
    val p: Pair<Void, Void>? = null
}

fun g() {
    class Nada
    val n: Nada? = null
}

class H {
    companion object {
        class Nothingness
    }
    val h: Nothingness? = null
}

open class Base {
    class Nada
}

val o = object : Base() {
    val n: Nada? = null
}

fun h() {
    open class LocalBase {
        inner class Void
    }
    class Sub : LocalBase() {
        fun f(v: Void?) {}
    }
}
