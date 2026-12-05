package fixtures

const val FOO = 1
const val FOO_BAR = 2
const val fooBar = 3
const val FooBar = 4
const val F1 = 5
const val _FOO = 6
const val ÉCLAIR = 7
private const val serialVersionUID = 1L
const val `QUOTED` = 8
const val `val` = 9

val topLevelVal = 1
val TOP_LEVEL_VAL = 2
val Top_Level = 3
var topLevelVar = 1
var TOP_LEVEL_VAR = 2
var `var with space` = 3
var `fun` = 4
var _backing = 5
val getterOnly: Int get() = 1

class Foo {
    val bar = 1
    val BAR = 2
    var Baz = 3
    val withGetter: Int
        get() = 1
    val WITH_GETTER: Int
        get() = 1
    var SetterFirst: Int = 0
        set(value) {
            field = value
        }
        get() = field
    var GetterFirst: Int = 0
        get() = field
        set(value) {
            field = value
        }
    private val _backing = 4
    val éclair = 5
    val Éclair = 6
    val a1B2 = 7
    val a_b = 8

    companion object {
        val COMPANION_VAL = 1
        var COMPANION_VAR = 2
        const val COMPANION_CONST = 3
        const val companionConst = 4
        val companionVal = 5
    }

    fun f() {
        val LOCAL = 1
        var localVar = 2
        val (A, b) = Pair(1, 2)
    }
}

object Singleton {
    val OBJECT_VAL = 1
    var OBJECT_VAR = 2
    override val OVERRIDE_VAL = 3
    @Suppress("PropertyName")
    var SUPPRESSED = 4
    @Suppress("ktlint:standard:property-naming")
    var SUPPRESSED_TOO = 5
}

interface I {
    val INTERFACE_VAL: Int
}

class Ctor(val CTOR_PARAM: Int, var ctorVar: Int)

val x = object {
    val OBJECT_EXPR_VAL = 1
}
