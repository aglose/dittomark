// Declarations whose types are written, or a literal: what greenlight can know for certain.
package typedprobe

typealias Flag = Boolean
typealias NFlag = Boolean?
typealias Text = String

interface HasFlag {
    val isFlag: Boolean
    val maybeFlag: Boolean?
}

class Holder(
    val ctorVal: Boolean,
    var ctorVar: Boolean,
    plainParam: Boolean,
    val nullableVal: Boolean?,
    val intVal: Int,
    val strVal: String,
    val aliasVal: Flag,
    val nAliasVal: NFlag,
    val textVal: Text,
    val unitVal: Unit,
) : HasFlag {
    override val isFlag: Boolean = true
    override val maybeFlag: Boolean? = null
    val memberFlag: Boolean = false
    val memberInt: Int = 1
    var memberVar: Boolean = true
    val memberString: String = "s"
    val aliasMember: Flag = true
    val nAliasMember: NFlag = null

    companion object {
        const val CONST_TRUE = true
        const val CONST_FALSE: Boolean = false
        const val CONST_INT = 3
        const val CONST_BIG = 3_000_000_000
        const val CONST_STR = "text"
        const val CONST_LONG = 5L
        const val CONST_CHAR = 'c'
        val companionFlag: Boolean = true
    }
}

object Registry {
    val objectFlag: Boolean = true
    const val OBJECT_CONST = false
    var objectVar: Boolean = false
}

val topFlag: Boolean = true
val topNullable: Boolean? = null
var topVar: Boolean = false
val topInt: Int = 4
val topString: String = "x"
val topUnit: Unit = Unit
const val TOP_CONST = true
const val TOP_CONST_NEG = -1
val topAlias: Flag = true
val topNAlias: NFlag = null
val Boolean.extensionFlag: Boolean get() = this
val topLiteralTrue = true
val topLiteralFalse = false
val topLiteralInt = 7
val topLiteralLong = 7L
val topLiteralString = "text"
val topLiteralChar = 'c'
val topLiteralHuge = 3_000_000_000
val topLiteralDouble = 1.5

fun boolFun(): Boolean = true
fun unitFun() {}
fun unitBlock() { val inner: Boolean = true }
fun intFun(): Int = 1
fun nullableFun(): Boolean? = null
fun aliasFun(): Flag = true
fun exprFun() = true

fun <T> generic(t: T, u: T?): T = t
fun <T : Boolean> boundedGeneric(t: T, u: T?): T = t

fun params(flag: Boolean, count: Int, text: String, maybe: Boolean?, aliased: Flag, nAliased: NFlag, nothing: Nothing?) {}

fun withCatch() {
    try {
        boolFun()
    } catch (e: Exception) {
    }
}

fun typedLambdas() {
    val typed = { flag: Boolean, count: Int -> flag && count > 0 }
    val ret: (Boolean) -> Unit = { it: Boolean -> }
    for (n: Int in 1..2) {
    }
    for (flag: Boolean in listOf(true)) {
    }
}

val functionTypeProperty: (Boolean) -> Unit = {}
val suspendFunctionTypeProperty: suspend () -> Unit = {}
val nullableFunctionType: ((Boolean) -> Unit)? = null
val receiverFunctionType: Boolean.() -> Boolean = { this }

class Overrides : HasFlag {
    override val isFlag: Boolean get() = true
    override val maybeFlag: Boolean? get() = null
}

abstract class Base {
    abstract val abstractFlag: Boolean
    open val openFlag: Boolean = true
    abstract fun abstractFun(flag: Boolean): Boolean
}

class Derived : Base() {
    override val abstractFlag: Boolean = true
    override val openFlag: Boolean = false
    override fun abstractFun(flag: Boolean): Boolean = flag
}
