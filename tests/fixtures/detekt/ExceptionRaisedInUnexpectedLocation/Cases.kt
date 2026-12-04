package cases

open class ExceptionRaisedInMethods {

    // reports 1 - method should not throw an exception
    override fun toString(): String {
        throw IllegalStateException()
    }

    // reports 1 - method should not throw an exception
    override fun hashCode(): Int {
        throw IllegalStateException()
    }

    // reports 1 - method should not throw an exception
    override fun equals(other: Any?): Boolean {
        throw IllegalStateException()
    }

    // reports 1 - method should not throw an exception
    @Suppress("ConstantConditionIf", "RedundantSuppression")
    protected fun finalize() {
        if (true) {
            throw IllegalStateException()
        }
    }
}

@Suppress("EqualsOrHashCode", "RedundantSuppression")
object ExceptionRaisedInMethodsObject {

    // reports 1 - method should not throw an exception
    override fun equals(other: Any?): Boolean {
        throw IllegalStateException()
    }
}

@Suppress("RedundantOverride", "RedundantSuppression")
open class NoExceptionRaisedInMethods {

    init {
        throw IllegalStateException()
    }

    override fun toString(): String {
        return super.toString()
    }

    override fun hashCode(): Int {
        return super.hashCode()
    }

    override fun equals(other: Any?): Boolean {
        return super.equals(other)
    }

    companion object {
        init {
            throw IllegalStateException()
        }
    }

    fun doSomeEqualsComparison() {
        throw IllegalStateException()
    }

    protected fun finalize() {
    }
}

// Not a configured name by default.
fun toDo() {
    throw IllegalStateException()
}

// Top level, with a receiver, with parameters: only the name matters.
fun toString(): String = throw IllegalStateException()

fun Any.hashCode(x: Int, y: Int): Int = if (x > y) throw IllegalStateException() else 1

fun `equals`(other: Any?): Boolean {
    listOf(1).forEach { if (it == 2) throw IllegalStateException() }
    return true
}

fun finalize() = run { error("no throw expression here") }

abstract class Abstract {
    abstract override fun toString(): String
    override fun hashCode(): Int = 1
}

class Nested {
    fun outer() {
        // A local function is never visited.
        fun toString(): String {
            throw IllegalStateException()
        }
        // Nor is a member of an object literal or a local class inside a function.
        val o = object {
            override fun toString(): String {
                throw IllegalStateException()
            }
        }
        class Local {
            override fun hashCode(): Int = throw IllegalStateException()
        }
        val anonymous = fun() {
            class Inner {
                override fun hashCode(): Int = throw IllegalStateException()
            }
        }
    }

    val inProperty = object {
        override fun toString(): String {
            throw IllegalStateException()
        }
    }

    val inLambda = run {
        object {
            override fun equals(other: Any?): Boolean = throw IllegalStateException()
        }
    }

    init {
        class InInit {
            override fun hashCode(): Int {
                val f = { throw IllegalStateException() }
                return 1
            }
        }
    }

    val getter: Int
        get() {
            class InGetter {
                override fun toString(): String = throw IllegalStateException()
            }
            return 1
        }

    override fun toString(): String {
        // The throw of a nested function still counts for the outer one.
        fun helper() {
            throw IllegalStateException()
        }
        return ""
    }

    @Suppress("ExceptionRaisedInUnexpectedLocation")
    override fun hashCode(): Int {
        throw IllegalStateException()
    }

    /**
     * Documented.
     */
    override fun equals(other: Any?): Boolean {
        throw IllegalStateException()
    }
}

interface WithDefault {
    fun finalize() {
        throw IllegalStateException()
    }
}

enum class E {
    A {
        override fun toString(): String = throw IllegalStateException()
    };
}
