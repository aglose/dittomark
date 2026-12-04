package fixtures

private val _topLevel = 1
val topLevel = 2

class Good {
    private val _elements = mutableListOf<String>()
    val elements: List<String>
        get() = _elements
}

class NotPrivate {
    val _elements = mutableListOf<String>()
    val elements: List<String>
        get() = _elements
}

class NoMatch {
    private val _orphan = 1
}

class BadCase {
    private val _Elements = 1
    val Elements = 2
    private val __double = 3
    private val _snake_case = 4
    val snake_case = 5
}

class PrivateMatch {
    private val _items = 1
    private val items = 2
    private val _things = 3
    internal val things = 4
    private val _stuff = 5
    protected val stuff = 6
}

class WithGetterFunction {
    private val _value = 1
    fun getValue(): Int = _value
    private val _other = 2
    fun getOther(x: Int): Int = _other + x
    private val _hidden = 3
    private fun getHidden(): Int = _hidden
}

class WithCompanion {
    val counter: Int
        get() = _counter

    companion object {
        private val _counter = 0
        val _publicInCompanion = 1
    }
}

class WithPrivateCompanion {
    val counter: Int
        get() = _counter

    private companion object {
        val _counter = 0
    }
}

open class Base {
    open val _open = 1
}

class Derived : Base() {
    override val _open = 2
}

class Underscore {
    private val _ = 1
}

class Local {
    val local = 1
    fun f() {
        val _local = 1
    }
}

class Suppressed {
    @Suppress("ktlint:standard:backing-property-naming")
    val _suppressed = 1

    @Suppress("PropertyName")
    val _suppressedToo = 1
}

class Unicode {
    private val _éclair = 1
    val éclair = 2
}
