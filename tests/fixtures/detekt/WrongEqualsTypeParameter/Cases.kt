package cases

class A1 {
    override fun equals(other: Any?): Boolean {
        return super.equals(other)
    }
}

class A2 {
    fun equals(other: String): Boolean {
        return super.equals(other)
    }
}

class A3 {
    fun equals(other: Any?, i: Int): Boolean {
        return super.equals(other)
    }
}

interface I4 {
    fun equals(other: Any?, i: Int): Boolean
    fun equals(): Boolean
}

class A4 : I4 {
    override fun equals(other: Any?, i: Int): Boolean {
        return super.equals(other)
    }

    override fun equals() = true
}

interface I5 {
    fun equals(other: String)
}

fun equals(other: String) {}
fun equals(other: Any?) {}

class Quirks {
    override fun equals(other: Any): Boolean = true
    fun equals(other: kotlin.Any?): Boolean = true
    fun equals(other: Any ?): Boolean = true
    fun equals(other: (Any?)): Boolean = true
    fun equals(other: @Suppress("x") Any?): Boolean = true
    fun equals(@Suppress("x") other: Any?): Boolean = true
    fun equals(vararg other: Any?): Boolean = true
    fun equals(other: Any? = null): Boolean = true
    fun `equals`(other: Int): Boolean = true
    fun Quirks.equals(other: Quirks): Boolean = true
    fun <T> equals(other: T): Boolean = true
    private fun equals(other: Any?/* c */): Boolean = true
    fun equals(other: /* c */ Any?): Boolean = true
    fun equals(other: kotlin .Any?): Boolean = true
    fun equals(other: Any??): Boolean = true
    fun equals(other: List<Any?>): Boolean = true
    fun equal(other: Int): Boolean = true
    fun Equals(other: Int): Boolean = true

    fun outer() {
        // not visited: the rule does not descend into a function
        fun equals(other: Int): Boolean = true
        val o = object {
            fun equals(other: Int): Boolean = true
        }
    }

    val p = object {
        fun equals(other: Int): Boolean = true
    }

    val l = {
        fun equals(other: Int): Boolean = true
    }

    val anon = fun(other: Int): Boolean = true

    init {
        fun equals(other: Int): Boolean = true
    }

    companion object {
        fun equals(other: Int): Boolean = true
    }

    interface Inner {
        fun equals(other: Int): Boolean
        // not visited: the rule does not descend into an interface
        class InInterface {
            fun equals(other: Int): Boolean = true
        }
    }

    fun interface Sam {
        fun equals(other: Int): Boolean
    }
}

object Obj {
    fun equals(other: Int): Boolean = true
}

enum class E {
    A {
        fun equals(other: Int): Boolean = true
    };

    fun equals(other: E): Boolean = true
}

val top = object {
    fun equals(other: Int): Boolean = true
}

val topLambda = {
    fun equals(other: Int): Boolean = true
}

annotation class Ann

@Suppress("WrongEqualsTypeParameter")
class Suppressed {
    fun equals(other: Int): Boolean = true
}

class SuppressedMember {
    @Suppress("WrongEqualsTypeParameter")
    fun equals(other: Int): Boolean = true
}
