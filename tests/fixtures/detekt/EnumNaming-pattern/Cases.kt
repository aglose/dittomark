package cases

enum class aBbD {
    enum1, enum2
}

enum class WorkFlow {
    ACTIVE, NOT_ACTIVE, Unknown, Number1
}

enum class WorkFlow2 {
    default
}

enum class WorkFlow3 {
    _Default
}

enum class WorkFlow4 {
    @Suppress("EnumNaming") _Default
}

enum class WorkFlow5 {
    @Suppress("EnumEntryName") _Default,
    @Suppress("naming") _Other,
}

enum class WorkFlow6 {
    _Default,
}

@Suppress("EnumNaming")
enum class WorkFlow7 {
    _Default,
}

enum class WithArgs(val x: Int) {
    GOOD(1),
    bad(2),
    `quoted`(3),
    `Quoted`(4),
    `With Space`(5),
    Ünicode(6),
    Cläss(7),
    A,
    a,
    A_1,
    `$x`(8);

    fun f() {}
}

enum class WithBodies {
    GOOD {
        override fun f() {}
    },
    bad_body {
        override fun f() {
            // An enum local to an entry's body is never reached.
        }
    },
    /** Documented. */
    documented,
    // comment
    commented,
    @Deprecated("x") annotated;

    abstract fun f()
}

class Outer {
    enum class Nested { lower, UPPER }
    companion object {
        enum class InCompanion { lower }
    }
    fun f() {
        val o = object {
            fun g() {}
        }
    }
}

fun local() {
    enum class Local { lower, Upper }
}

interface I {
    enum class InInterface { lower_case }
}

enum class Empty

enum class OnlySemicolon { ; fun f() {} }

enum class InsideEntry {
    OUTER {
        fun f() {
            enum class Hidden { hidden_lower }
        }
    },
    outer2 {
        val o = object {
            fun g() {
                enum class Hidden2 { hidden_lower2 }
            }
        }
    }
}
