package fixtures.toomanyfunctions.adversarial

// Every threshold is 1: two functions are too many.

open class Base(val a: Any? = null)

fun take(vararg a: Any?): Any? = a

// --- what kind of thing it is

fun interface Sam {
    fun call()
    fun other() = Unit
}

sealed interface Sealed {
    fun a()
    fun b()
}

annotation class WithCompanion {
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

data object Data {
    fun a() = Unit
    fun b() = Unit
}

@JvmInline
value class Wrapped(val v: Int) {
    fun a() = Unit
    fun b() = Unit
}

abstract class Abstract {
    abstract fun a()
    abstract fun b()
}

class `Quoted Class`<T> {
    fun a() = Unit
    fun b() = Unit
}

object `Quoted Object` {
    fun a() = Unit
    fun b() = Unit
}

interface `Quoted Interface` {
    fun a()
    fun b()
}

enum class `Quoted Enum` {
    `Quoted Entry` {
        fun a() = Unit
        fun b() = Unit
    };

    fun a() = Unit
    fun b() = Unit
}

// An enum's entries' functions are not the enum's.
enum class OnlyEntries {
    A {
        fun a() = Unit
    },
    B {
        fun a() = Unit
        fun b() = Unit

        val literal = object {
            fun a() = Unit
            fun b() = Unit
        }
    },
    C(object {
        fun a() = Unit
        fun b() = Unit
    });

    constructor(a: Any? = null)

    fun own() = Unit
}

// --- what counts as a function

class OnlyFunctionsCount {
    constructor()
    constructor(i: Int)

    val property = fun() {}
    val other = fun() {}
    val lambda = {}
    val getter: Int
        get() = 1
    var setter: Int
        get() = 1
        set(value) {}

    init {
    }

    fun single() {
        fun local1() {}
        fun local2() {}
    }
}

class EveryKindOfFunction {
    operator fun plus(i: Int) = i
    infix fun String.ext(i: Int) = i
}

class Generics {
    fun <T> a() = Unit
    suspend inline fun <reified T> T.b() where T : Any = Unit
}

// --- companions: where the finding is

class CompanionPlain {
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionNamed {
    companion object Named {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionDocumented {
    val before = 1

    /**
     * Doc.
     */
    @Suppress("unused")
    private
    companion object : Base() {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionCommented {
    val before = 1 // trailing comment

    // comment, after a blank line
    /* and another */
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionAfterTrailing {
    val before = 1 /* trailing */ /** doc on the same line */ companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionFirst { // trailing the brace
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionFirstCommented {
    // comment directly under the brace
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

class CompanionSuppressed {
    @Suppress("TooManyFunctions")
    companion object {
        fun a() = Unit
        fun b() = Unit
    }
}

// --- where classes and objects are looked for

val inProperty = object {
    fun a() = Unit
    fun b() = Unit
}

val inPropertyAnnotated = @Suppress("unused") object {
    fun a() = Unit
    fun b() = Unit
}

val inPropertyCall = take(
    // comment
    object {
        fun a() = Unit
        fun b() = Unit
    },
    /** doc */
    object : Base() {
        fun a() = Unit
        fun b() = Unit
    }
)

val inLambda = run {
    class Local {
        fun a() = Unit
        fun b() = Unit
    }

    object : Base() {
        fun a() = Unit
        fun b() = Unit
    }
}

val inAnonymousFunction = fun(): Any {
    class Local {
        fun a() = Unit
        fun b() = Unit
    }

    return object {
        fun a() = Unit
        fun b() = Unit
    }
}

val inAccessor: Any
    get() {
        class Local {
            fun a() = Unit
            fun b() = Unit
        }
        return object {
            fun a() = Unit
            fun b() = Unit
        }
    }

val byDelegate by lazy {
    object {
        fun a() = Unit
        fun b() = Unit
    }
}

fun inFunction(
    default: Any = object {
        fun a() = Unit
        fun b() = Unit
    }
): Any {
    class Local {
        fun a() = Unit
        fun b() = Unit
    }
    return object {
        fun a() = Unit
        fun b() = Unit
    }
}

fun inFunctionLambda() = run {
    object {
        fun a() = Unit
        fun b() = Unit
    }
}

class Holder(
    val default: Any = object {
        fun a() = Unit
        fun b() = Unit
    }
) : Base(object {
    fun a() = Unit
    fun b() = Unit
}) {
    constructor(i: Int) : this(object {
        fun a() = Unit
        fun b() = Unit
    }) {
        class Local {
            fun a() = Unit
            fun b() = Unit
        }
    }

    init {
        class Local {
            fun a() = Unit
            fun b() = Unit
        }
    }

    val member = object {
        fun a() = Unit
        fun b() = Unit
    }

    fun method() {
        class Local {
            fun a() = Unit
            fun b() = Unit
        }
    }

    class Nested {
        fun a() = Unit
        fun b() = Unit

        inner class Deeper {
            fun a() = Unit
            fun b() = Unit
        }
    }
}

class Delegating(base: Runnable) : Runnable by object : Runnable {
    override fun run() = Unit
    fun other() = Unit
}

typealias Alias = Base

@Suppress("TooManyFunctions")
class Suppressed {
    fun a() = Unit
    fun b() = Unit

    object InSuppressed {
        fun a() = Unit
        fun b() = Unit
    }
}

class NoBody

class EmptyBody {
}

class One {
    fun a() = Unit
}
