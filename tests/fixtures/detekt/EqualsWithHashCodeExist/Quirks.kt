package cases

override fun equals(other: Any?): Boolean = true

object Obj {
    override fun equals(other: Any?): Boolean = true
}

interface Iface {
    override fun hashCode(): Int
}

/**
 * Doc.
 */
class Outer {
    /** A companion without a name is reported where it starts: at its doc. */
    companion object {
        override fun hashCode(): Int = 1
    }

    class Nested {
        override fun equals(other: Any?): Boolean = true
    }

    override fun equals(other: Any?): Boolean = true
    override fun hashCode(): Int = 1
}

class NamedCompanion {
    // a comment
    @Suppress("x")
    private companion object Named {
        override fun hashCode(): Int = 1
    }
}

class PlainCompanion {
    // a comment bound to the companion
    companion object {
        override fun hashCode(): Int = 1
    }
}

class AnnotatedCompanion {
    @Suppress("x") companion object {
        override fun hashCode(): Int = 1
    }
}

class OuterOnlyInNested {
    class Nested {
        override fun equals(other: Any?): Boolean = true
        override fun hashCode(): Int = 1
    }
}

class OuterViolatesNestedFine {
    override fun hashCode(): Int = 1
    class Nested {
        override fun equals(other: Any?): Boolean = true
    }
}

data class DataOuter(val i: Int) {
    // not visited: the rule does not descend into a data class
    class Nested {
        override fun equals(other: Any?): Boolean = true
    }
    object O {
        override fun hashCode(): Int = 1
    }
}

class InFunction {
    fun f() {
        // not visited: the rule does not descend into a function
        class Local {
            override fun equals(other: Any?): Boolean = true
        }
        val o = object {
            override fun hashCode(): Int = 1
        }
    }
}

class WithObjectLiteral {
    val o = object {
        override fun hashCode(): Int = 1
    }

    val p = /* c */ object : Any() {
        override fun equals(other: Any?): Boolean = true
    }

    val fine = object {
        override fun equals(other: Any?): Boolean = true
        override fun hashCode(): Int = 1
    }
}

val top = object {
    override fun equals(other: Any?): Boolean = true
}

val topLambda = run {
    object {
        override fun hashCode(): Int = 1
    }
}

enum class E {
    A {
        override fun hashCode(): Int = 1
    },
    B {
        override fun equals(other: Any?): Boolean = true
        override fun hashCode(): Int = 1
    },
    C;

    override fun equals(other: Any?): Boolean = true
}

enum class E2 {
    A {
        override fun equals(other: Any?): Boolean = true
    };

    override fun equals(other: Any?): Boolean = true
    override fun hashCode(): Int = 1
}

class Twice {
    override fun equals(other: Any?): Boolean = true
    override fun equals(other: Any?): Boolean = false
}

class NotOverride {
    fun equals(other: Any?): Boolean = true
}

class WrongParam {
    override fun equals(other: Any): Boolean = true
}

class HashWithParam {
    override fun hashCode(seed: Int): Int = 1
}

class Backticks {
    override fun `hashCode`(): Int = 1
}

class InInitializerLambda {
    // a function in a lambda in a property initializer still counts for the class
    val x = run {
        override fun hashCode(): Int = 1
    }
}

class InInit {
    init {
        override fun equals(other: Any?): Boolean = true
    }
}

class InAccessor {
    val x: Int
        get() {
            override fun equals(other: Any?): Boolean = true
            return 1
        }
}

class AnonymousFunctionHolder {
    val f = fun() {
        class Local {
            override fun equals(other: Any?): Boolean = true
        }
    }
}

annotation class Ann

sealed class Sealed {
    override fun hashCode(): Int = 1
    data object D : Sealed() {
        override fun equals(other: Any?): Boolean = true
    }
}

@Suppress("EqualsWithHashCodeExist")
class Suppressed {
    override fun hashCode(): Int = 1
}

class `Back Ticked` {
    override fun hashCode(): Int = 1
}

class WithSecondary {
    constructor(x: Int) {
        val o = object {
            override fun hashCode(): Int = 1
        }
    }
    constructor() : this(object {
        override fun hashCode(): Int = 1
    }.hashCode())
}

class SuperArg : Base3(object {
    override fun hashCode(): Int = 1
})

open class Base3(val a: Any)

class DefaultParam(val a: Any = object {
    override fun hashCode(): Int = 1
})
