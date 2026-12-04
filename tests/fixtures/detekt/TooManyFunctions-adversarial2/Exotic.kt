@file:JvmName("Exotic")

package fixtures.toomanyfunctions.adversarial2

expect fun platform(): String
actual fun platformActual(): String = ""
tailrec fun rec(n: Int): Int = if (n == 0) 0 else rec(n - 1)
context(s: String) fun withContext() {}
fun <T> generic(t: T) = t
fun `back ticked`() {}
private inline fun privateInline() {}
external fun ext()

typealias Alias = String

class `Back Ticked Class` {
    fun a() {}
}

class Secondary {
    constructor() {
        class InConstructor {
            fun a() {}
        }
    }
    init {
        object : Any() {
            fun a() {}
        }
    }
    val p: Any
        get() {
            class InGetter {
                fun a() {}
            }
            return InGetter()
        }
    var q: Any = 1
        set(value) {
            object {
                fun a() {}
            }
        }
}

val delegated by lazy {
    object {
        fun a() {}
    }
}

class SuperCall : Base(object : Any() {
    fun a() {}
})

open class Base(a: Any)

enum class E(val o: Any) {
    A(object { fun a() {} }) {
        fun b() {}
    },
    B(1);
    fun c() {}
}

annotation class Ann {
    fun a()
}

data object DataObj {
    fun a() {}
}

value class Value(val v: Int) {
    fun a() {}
}

sealed interface Sealed {
    fun a()
    fun b()
}

fun interface Sam {
    fun a()
}

inline fun <reified T> anon() = fun() {
    class InAnon {
        fun a() {}
    }
}
