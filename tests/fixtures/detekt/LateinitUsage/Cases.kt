package cases

import kotlin.SinceKotlin

class SomeRandomTest {
    lateinit var v1: String
    @SinceKotlin("1.0.0") private lateinit var v2: String
}

lateinit var top: String

/** Doc. */
lateinit var documented: String

// comment
lateinit var commented: String

class Other {
    /**
     * Doc.
     */
    @Suppress("x")
    private lateinit var a: String

    // line comment

    lateinit var afterBlank: String

    val x = 1 // trailing
    lateinit var afterTrailing: String

    /* block */ lateinit var b: String

    @field:Suppress("y")
    // between annotation and modifiers
    internal lateinit var c: String

    companion object {
        lateinit var inCompanion: String
    }

    object Nested {
        lateinit var inObject: String
    }

    fun f() {
        lateinit var local: String
        val o = object {
            lateinit var inLiteralInFun: String
        }
        val l = {
            lateinit var inLambda: String
        }
    }

    // not visited: the rule does not descend into a property
    val holder = object {
        lateinit var inLiteral: String
    }

    val lazyHolder by lazy {
        lateinit var inDelegate: String
        1
    }

    val got: Int
        get() {
            lateinit var inGetter: String
            return 1
        }

    init {
        lateinit var inInit: String
    }

    var lateinit: String = ""
    val notLate = 1
}

@Suppress("LateinitUsage")
class Suppressed {
    lateinit var s: String
}

class SuppressedMember {
    @Suppress("LateinitUsage")
    lateinit var s: String
}

enum class E {
    A {
        lateinit var inEntry: String
    };

    lateinit var inEnum: String
}

interface I {
    lateinit var inInterface: String
}

class Ctor(lateinit var p: String)

fun topFun() {
    lateinit var x: String
}
