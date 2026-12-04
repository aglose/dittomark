package cases

import kotlin.SinceKotlin

class SomeRandomTest {
    lateinit var v1: String
    @SinceKotlin("1.0.0") private lateinit var v2: String

    fun f() {
        lateinit var local: String
    }

    // the nearest class is what counts, objects are skipped over
    companion object {
        lateinit var inCompanion: String
    }

    class Inner {
        lateinit var inInner: String
    }

    class InnerTest {
        lateinit var inInnerTest: String
    }
}

class SomeRandomTest1234 {
    lateinit var v1: String

    object O {
        lateinit var inObject: String
    }

    class InnerTest {
        lateinit var ignored: String
        fun g() {
            val o = object {
                lateinit var alsoIgnored: String
            }
        }
    }
}

class Test {
    lateinit var tooShort: String
}

class xTest {
    lateinit var x: String
}

class `My Test` {
    lateinit var spaced: String
}

class `MyTest` {
    lateinit var ticked: String
}

object ObjectTest {
    lateinit var inObject: String
}

lateinit var top: String

fun topTest() {
    lateinit var local: String
    class LocalTest {
        lateinit var inLocal: String
    }
}

enum class EnumTest {
    A {
        lateinit var inEntry: String
    };

    lateinit var inEnum: String
}

enum class Enum2 {
    ATest {
        lateinit var inEntry: String
    }
}

interface IfaceTest {
    lateinit var x: String
}
