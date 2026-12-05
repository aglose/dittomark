package own1

enum class Color {
    RED {
        fun red() {}
        val Red = 1
    },
    GREEN,
    ;

    fun color() {}
    val COLOR = 1
}

interface Shape {
    fun shape()
    val shape: Int
    companion object {
        fun shape() {}
    }
}

class Case(val case: Int, var CASE: Int) {
    fun CASE() {}
    val `case`: Int = 0
    fun `Case`() {}
    fun caseX() {}
    class Inner {
        fun inner() {}
        fun case() {}
    }
    object Obj {
        fun obj() {}
        fun case() {}
    }
    inner class Deep {
        val deep = 1
    }
    fun local() {
        class Local {
            fun local() {}
        }
        val o = object {
            fun anonymous() {}
        }
    }
}

object Single {
    fun single() {}
    val SINGLE = 1
    override fun toString() = "single"
    fun other() {}
}

data object Data {
    fun data() {}
}

abstract class Base {
    abstract fun base()
    open val base: Int = 0
}

class Derived : Base() {
    override fun base() {}
    override val base: Int = 1
    fun derived() {}
    var derived: Int = 0
}

annotation class Ann {
    val ann: Int get() = 0
}

sealed class Sealed {
    fun sealed() {}
}

class Straße {
    fun STRASSE() {}
    fun straße() {}
}

class Ünder {
    fun ÜNDER() {}
    fun ünder() {}
}

class Suppressed {
    @Suppress("MemberNameEqualsClassName")
    fun suppressed() {}
}
