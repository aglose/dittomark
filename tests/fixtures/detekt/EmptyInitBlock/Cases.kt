package cases

class A { init {} }

class B {
    init { }
    init { // c
    }
    init { /* c */ }
    init { println() }
    init { ; }
    init
    {
    }
}

object O { init {} }

enum class E {
    X { init {} };

    init {}
}

class C { companion object { init {} } }

class NestedInEmptyLooking {
    init {
        class L { init {} }
        val o = object { init {} }
    }
}

class NestedInNonEmpty {
    init {
        println()
        run { val o = object { init {} } }
    }
}

class NotNested {
    val o = object { init {} }

    fun f() {
        class L { init {} }
    }

    constructor() {
        val p = object { init {} }
    }
}

class Annotated {
    @Suppress("x") init {}
}
