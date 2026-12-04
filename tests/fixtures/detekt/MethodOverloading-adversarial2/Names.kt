package fixtures.methodoverloading.adversarial2

// A name in backticks is the name without them.
fun plain() {}
fun `plain`(i: Int) {}

// A backticked name that reads like an extension's key is counted with the extension.
fun String.ext() {}
fun `String.ext`(i: Int) {}

// Generic receivers, as written.
fun <T> T.gen() {}
fun <T> T.gen(i: Int) {}
fun <T : Any> List<T>.gen() {}
fun <T> List<T>.gen(i: Int) {}

// A receiver with a comment inside or around it.
fun List</* c */Int>.com() {}
fun List</* c */Int>.com(i: Int) {}
fun /* before */ Int.around() {}
fun Int /* after */ .around(i: Int) {}

// Context parameters and receivers are not the receiver.
context(s: String) fun ctx() {}
context(s: String) fun ctx(i: Int) {}

// A suspend function type as a receiver.
fun (suspend () -> Unit).sus() {}
fun (suspend () -> Unit).sus(i: Int) {}

// A receiver over several lines.
fun Map<
    String,
    Int
    >.multi() {}
fun Map<
    String,
    Int
    >.multi(i: Int) {}

class CompanionBlocks {
    companion {
        fun a() {}
        fun a(i: Int) {}
    }
    fun a(s: String) {}
}

enum class E {
    A {
        override fun f() {}
        fun g() {}
    },
    B {
        override fun f() {}
        fun g() {}
        val o = object {
            override fun toString() = ""
            fun toString(i: Int) = ""
        }
    };
    abstract fun f()
    fun g(i: Int) {}
}

interface I {
    fun i()
    fun i(a: Int)
}

class Outer {
    fun x() {}
    fun x(i: Int) {}
    inner class Inner {
        fun x() {}
        fun x(i: Int) {}
    }
    init {
        class InInit {
            fun y() {}
            fun y(i: Int) {}
        }
    }
}

val anonymous = fun() {
    class InAnon {
        fun z() {}
        fun z(i: Int) {}
    }
}
