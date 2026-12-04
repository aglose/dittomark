// No package; a comment first.

class TwoNames {
    fun a() {}
    fun a(i: Int) {}
    fun a(i: String) {}
    fun b() {}
    fun b(i: Int) {}
    fun b(i: String) {}
    fun b(i: Long) {}
    fun String.a() {}
    fun String.a(i: Int) {}
    fun String.a(i: String) {}
}

interface Interface {
    fun a()
    fun a(i: Int)
    fun a(i: String) {}
}

class WithCompanions {
    // A comment above the companion.
    companion object {
        fun f() {}
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

class WithDocumentedCompanion {
    /**
     * Doc.
     */
    @Suppress("unused")
    private companion object {
        fun f() {}
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

class WithNamedCompanion {
    companion object Named {
        fun f() {}
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

val literal = /* c */ object : Runnable {
    override fun run() {}
    fun run(i: Int) {}
    fun run(i: Int, j: Int) {}
}

// Overrides in enum entries are not counted, for the enum and for the entry.
enum class Overrides {
    E1 {
        override fun f() {}
        override fun f(i: Int) {}
        override fun f(i: String) {}
    },
    E2 {
        override fun f() {}
    };

    open fun f() {}
    open fun f(i: Int) {}
    open fun f(i: String) {}
}

// Other functions of the entries count for the enum, and for the entry.
enum class Entries {
    E1 {
        fun g() {}
        fun g(i: Int) {}
        fun g(i: String) {}
        fun h() {}
    },
    E2 {
        fun h(i: Int) {}
    },
    E3 {
        fun h(i: String) {}
    },
    E4;
}

// An object in an enum entry: the nearest class around its functions is the entry, so its
// overrides are not counted either. In a class in the entry they are.
enum class Deep {
    E {
        val o = object : Runnable {
            override fun run() {}
            override fun run(i: Int) {}
            override fun run(i: String) {}
        }

        inner class C {
            override fun run() {}
            override fun run(i: Int) {}
            override fun run(i: String) {}
        }
    };

    object Named {
        override fun run() {}
        override fun run(i: Int) {}
        override fun run(i: String) {}
    }
}

// Overrides count anywhere else.
class Plain : Base() {
    override fun f() {}
    override fun f(i: Int) {}
    override fun f(i: String) {}
}

open class Base {
    open fun f() {}
    open fun f(i: Int) {}
}

@Suppress("MethodOverloading")
class Suppressed {
    fun f() {}
    fun f(i: Int) {}
    fun f(i: String) {}
}

class Local {
    fun method() {
        class InFunction {
            fun f() {}
            fun f(i: Int) {}
            fun f(i: String) {}
        }
        val f = fun() {}
        val g = fun() {}
        val h = fun() {}
    }

    init {
        fun i() {}
        fun i(i: Int) {}
        fun i(i: String) {}
    }
}
