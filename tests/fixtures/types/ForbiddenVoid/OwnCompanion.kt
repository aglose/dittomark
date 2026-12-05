package p.companion

class C {
    companion object {
        class Void
    }
    fun f(v: Void?) {}
    class Inner {
        val x: Void? = null
    }
}

open class Base {
    companion object {
        class Void
    }
}

class Derived : Base() {
    fun f(v: Void?) {}
}

interface WithNested {
    class Void
}

class Impl : WithNested {
    fun f(v: Void?) {}
}

fun anon() {
    object : WithNested {
        fun f(v: Void?) {}
    }
    object : Base() {
        fun f(v: Void?) {}
    }
    class L : WithNested {
        fun f(v: Void?) {}
    }
    object : Runnable {
        override fun run() {
            val x: Void? = null
        }
    }
}

open class Mid : Base()
class Leaf : Mid() {
    fun f(v: Void?) {}
}

class SuperPos : B2<Void>() {
    class Void
}
open class B2<T>
