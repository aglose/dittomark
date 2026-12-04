package fixtures.methodoverloading.adversarial

interface Api {
    fun f()
    fun f(i: Int)
    fun g()
}

fun interface Sam {
    fun call()
    fun other() {}
    fun other(i: Int) {}
}

@JvmInline
value class Wrapped(val v: Int) {
    fun f() {}
    fun f(i: Int) {}
}

annotation class WithCompanion {
    companion object {
        fun f() {}
        fun f(i: Int) {}
    }
}

data object Data {
    fun f() {}
    fun f(i: Int) {}
}

sealed interface Sealed {
    fun f()
    fun f(i: Int)

    // comment bound to the companion
    private companion object {
        fun f() {}
        fun f(i: Int) {}
    }
}

class Companions {
    /**
     * Doc.
     */
    @Suppress("unused")
    internal
    companion object : Api {
        override fun f() {}
        override fun f(i: Int) {}
        override fun g() {}
    }
}

class NamedCompanion {
    companion object Named {
        fun f() {}
        fun f(i: Int) {}
    }
}

class `Quoted Class` {
    fun `a b`() {}
    fun `a b`(i: Int) {}
    fun String.`a b`() {}
    fun String.`a b`(i: Int) {}
}

class Generic<T> {
    fun T.ext() {}
    fun T.ext(i: Int) {}
    fun <R> R.ext() {}
    fun <R> R.ext(i: Int) {}
    fun Generic<T>.ext() {}
    fun Generic<T>.ext(i: Int) {}
}

// Only functions count: not constructors, properties, accessors or local functions.
class NotFunctions {
    constructor()
    constructor(i: Int)
    val f = 1
    val g: Int
        get() {
            fun f() {}
            return 1
        }
    fun f() {
        fun f() {}
        fun f(i: Int) {}
        fun g() {}
        fun g(i: Int) {}
    }
    init {
        fun f() {}
    }
    class f
    object g
}

// Overrides count outside an enum entry.
class Overrides : Api {
    override fun f() {}
    override fun f(i: Int) {}
    override fun g() {}
}

enum class Entries : Api {
    A {
        override fun f() {}
        override fun f(i: Int) {}
        fun own() {}
        fun own(i: Int) {}
        fun String.ext() {}
        override fun String.ext(i: Int) {}
    },
    B {
        fun own() {}
        fun String.ext() {}
        val literal = object : Api {
            override fun f() {}
            override fun f(i: Int) {}
            override fun g() {}
            fun h() {}
            fun h(i: Int) {}
        }
        inner class Inner : Api {
            override fun f() {}
            override fun f(i: Int) {}
            override fun g() {}
        }
    },
    C,
    D();

    override fun f() {}
    override fun f(i: Int) {}
    override fun g() {}
    open fun String.ext(i: Int) {}
}

enum class OnlyEntries {
    A {
        fun f() {}
    },
    B {
        fun f() {}
    },
}

// Classes and object literals wherever they are.
val inProperty = object {
    fun f() {}
    fun f(i: Int) {}
}

val inLambda = run {
    class Local {
        fun f() {}
        fun f(i: Int) {}
    }
    object : Api {
        override fun f() {}
        override fun f(i: Int) {}
        override fun g() {}
    }
}

fun inFunction(
    default: Any = object {
        fun f() {}
        fun f(i: Int) {}
    }
): Any {
    class Local {
        fun f() {}
        fun f(i: Int) {}

        inner class Deeper {
            fun f() {}
            fun f(i: Int) {}
        }
    }
    return listOf(
        // comment
        object {
            fun f() {}
            fun f(i: Int) {}
        },
        @Suppress("unused") object {
            fun f() {}
            fun f(i: Int) {}
        },
        @Suppress("MethodOverloading") object {
            fun f() {}
            fun f(i: Int) {}
        },
    )
}

class Delegating(api: Api) : Api by object : Api {
    override fun f() {}
    override fun f(i: Int) {}
    override fun g() {}
} {
    constructor() : this(object : Api {
        override fun f() {}
        override fun f(i: Int) {}
        override fun g() {}
    })
}

class Outer {
    fun f() {}

    class Nested {
        fun f() {}
        fun f(i: Int) {}
    }

    inner class Inner {
        fun f() {}
    }

    fun f(i: Int) {}
}

@Suppress("MethodOverloading")
class Suppressed {
    fun f() {}
    fun f(i: Int) {}

    class NestedInSuppressed {
        fun f() {}
        fun f(i: Int) {}
    }
}

class SuppressedMember {
    @Suppress("MethodOverloading")
    fun f() {}
    fun f(i: Int) {}
}

class NoBody

object EmptyBody {
}
