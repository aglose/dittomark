package fixtures.toomanyfunctions

class Twelve {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

class Eleven {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
}

interface TwelveInterface {
    fun f0()
    fun f1()
    fun f2()
    fun f3()
    fun f4()
    fun f5()
    fun f6()
    fun f7()
    fun f8()
    fun f9()
    fun f10()
    fun f11()
}

interface ElevenInterface {
    fun f0()
    fun f1()
    fun f2()
    fun f3()
    fun f4()
    fun f5()
    fun f6()
    fun f7()
    fun f8()
    fun f9()
    fun f10()
}

fun interface TwelveFunInterface {
    fun f0()
    fun g0() = Unit
    fun g1() = Unit
    fun g2() = Unit
    fun g3() = Unit
    fun g4() = Unit
    fun g5() = Unit
    fun g6() = Unit
    fun g7() = Unit
    fun g8() = Unit
    fun g9() = Unit
    fun g10() = Unit
}

object TwelveObject {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

object ElevenObject {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
}

enum class TwelveEnum {
    A, B;

    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

enum class ElevenEnum {
    A, B;

    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
}

// An enum entry is a class of its own.
enum class Entries {
    A {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    },
    B {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
    };
}

class Outer {
    // An unnamed companion is called Companion, and reported where it starts.
    /** Doc. */
    companion object {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    }

    class Nested {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    }

    // An object literal has no name.
    val literal = object : Any() {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    }

    val lambda = run {
        class InLambda {
            fun f0() = Unit
            fun f1() = Unit
            fun f2() = Unit
            fun f3() = Unit
            fun f4() = Unit
            fun f5() = Unit
            fun f6() = Unit
            fun f7() = Unit
            fun f8() = Unit
            fun f9() = Unit
            fun f10() = Unit
            fun f11() = Unit
        }
        1
    }

    init {
        class InInit {
            fun f0() = Unit
            fun f1() = Unit
            fun f2() = Unit
            fun f3() = Unit
            fun f4() = Unit
            fun f5() = Unit
            fun f6() = Unit
            fun f7() = Unit
            fun f8() = Unit
            fun f9() = Unit
            fun f10() = Unit
            fun f11() = Unit
        }
    }

    // Nothing declared inside a function is looked at.
    fun method() {
        class Local {
            fun f0() = Unit
            fun f1() = Unit
            fun f2() = Unit
            fun f3() = Unit
            fun f4() = Unit
            fun f5() = Unit
            fun f6() = Unit
            fun f7() = Unit
            fun f8() = Unit
            fun f9() = Unit
            fun f10() = Unit
            fun f11() = Unit
        }
        val o = object : Any() {
            fun f0() = Unit
            fun f1() = Unit
            fun f2() = Unit
            fun f3() = Unit
            fun f4() = Unit
            fun f5() = Unit
            fun f6() = Unit
            fun f7() = Unit
            fun f8() = Unit
            fun f9() = Unit
            fun f10() = Unit
            fun f11() = Unit
        }
    }
}

class NamedCompanion {
    companion object Named {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    }
}

class PlainCompanion {
    // A comment above.
    @Suppress("unused")
    private companion object {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
        fun f5() = Unit
        fun f6() = Unit
        fun f7() = Unit
        fun f8() = Unit
        fun f9() = Unit
        fun f10() = Unit
        fun f11() = Unit
    }
}

// Only functions count: properties, constructors, initializers and nested classes do not.
class Mixed(val a: Int) {
    constructor() : this(1)
    init { println() }
    val p = 1
    val q get() = 2
    class C
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
}

@Suppress("TooManyFunctions")
class Suppressed {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

data class Data(val a: Int) {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

annotation class Ann

sealed class Sealed {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
    fun f6() = Unit
    fun f7() = Unit
    fun f8() = Unit
    fun f9() = Unit
    fun f10() = Unit
    fun f11() = Unit
}

abstract class Abstract {
    abstract fun f0()
    abstract fun f1()
    abstract fun f2()
    abstract fun f3()
    abstract fun f4()
    abstract fun f5()
    abstract fun f6()
    abstract fun f7()
    abstract fun f8()
    abstract fun f9()
    abstract fun f10()
    abstract fun f11()
}

// Eleven top-level functions: allowed.
fun top0() = Unit
fun top1() = Unit
fun top2() = Unit
fun top3() = Unit
fun top4() = Unit
fun top5() = Unit
fun top6() = Unit
fun top7() = Unit
fun top8() = Unit
fun top9() = Unit
fun top10() = Unit
