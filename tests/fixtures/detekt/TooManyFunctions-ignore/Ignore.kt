package fixtures.toomanyfunctions

annotation class Preview
annotation class Other
annotation class Generic<T>
annotation class Unrelated

@Deprecated("")
fun f() {
}

@Deprecated("")
fun g() {
}

private fun h() = Unit
internal fun i() = Unit
@Preview
fun j() = Unit
fun counted() = Unit

class Deprecateds {
    @Deprecated("")
    fun f() {
    }

    @kotlin.Deprecated("")
    fun g() {
    }

    @[Deprecated("") Unrelated]
    fun h() {
    }

    fun counted() = Unit
}

class Privates {
    private fun f() {}
    private fun g() {}
    protected fun counted() {}
}

class Internals {
    internal fun f() {}
    internal fun g() {}
    public fun counted() {}
}

interface I {
    fun a() = Unit
    fun b() = Unit
}

class Overrides : I {
    override fun a() = Unit
    override fun b() = Unit
    fun counted() = Unit
}

class Annotated {
    fun a() = Unit

    @Preview
    fun b() = Unit

    @Preview()
    fun c() = Unit

    @fixtures.toomanyfunctions.Preview
    fun d() = Unit

    @[Unrelated Other]
    fun e() = Unit

    @Unrelated @Other
    fun f() = Unit
}

// Annotations that do not count: another name, the name as a type argument.
class NotIgnored {
    @Unrelated
    fun a() = Unit

    @Generic<Preview>
    fun b() = Unit
}

class Two {
    fun a() = Unit
    fun b() = Unit

    @Preview
    fun c() = Unit

    @Preview
    fun d() = Unit
}

enum class E {
    A {
        override fun x() = Unit
        private fun y() = Unit
        internal fun z() = Unit
    },
    B {
        override fun x() = Unit
        fun y() = Unit
        fun z() = Unit
    };

    abstract fun x()
    @Deprecated("")
    fun old() = Unit
}

object O {
    @Deprecated("")
    private fun a() = Unit
    internal fun b() = Unit
    fun c() = Unit
    @`Preview`
    fun d() = Unit
}
