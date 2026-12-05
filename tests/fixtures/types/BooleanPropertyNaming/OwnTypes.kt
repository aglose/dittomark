package own.types

typealias Flag = Boolean
typealias MaybeFlag = Flag?
typealias Wrapper<T> = T

class Generic<T>(val value: T, val flag: Boolean)

class Types(
    val aliased: Flag,
    val aliasedNullable: MaybeFlag,
    val wrapped: Wrapper<Boolean>,
    val javaBoolean: java.lang.Boolean?,
    val plainParam: Boolean,
    plain: Boolean,
    val count: Int,
    vararg val many: Boolean,
    val generic: Generic<Boolean>,
    val function: () -> Boolean,
    val array: Array<Boolean>,
    val list: List<Boolean>,
    val nullableFn: (() -> Boolean)?,
) {
    val fromLiteral = true
    val fromComparison = 1 < 2
    val fromNot = !fromLiteral
    val fromCall = listOf(1).isEmpty()
    val fromString = "a".equals("b")
    val viaGenericField = generic.flag
    val viaGenericValue = generic.value
    val lazyDelegate by lazy { true }
    val lazyTyped: Boolean by lazy { true }
    val lazyNullable: Boolean? by lazy { null }
    val getterOnly get() = fromLiteral
    val getterTyped: Boolean get() = fromLiteral
    var withGetterAndSetter: Boolean
        get() = fromLiteral
        set(value) {}
    lateinit var late: java.lang.Boolean
    private val hidden = false
    val ifExpr = if (fromLiteral) true else false
    val elvis = (null as Boolean?) ?: false
    val notNull = (null as Boolean?)!!
    val javaStatic = java.lang.Boolean.valueOf(true)
    val javaField = java.lang.Boolean.TRUE
    val javaParse = java.lang.Boolean.parseBoolean("true")
    val javaSystem = System.getProperty("a") == null
    val isAllowed = true
    val hasThing = true
    val areThings = true
    val Isnt = true
    val ISNT = true
    val `is quoted` = true
    val `quoted` = true
    val anIsolated = true
    val unresolved = unknownThing()
    val unresolvedTyped: Unresolved = unknownThing()
    val tail: Boolean? = null

    companion object {
        const val CONSTANT = true
        val inCompanion = false
        @JvmField val jvmField = false
    }

    object Inner {
        val inObject = false
    }
}

val Types.extension: Boolean get() = true
var topLevel = false
val topLevelDelegated by lazy { false }
const val TOP_CONST = true

fun locals(parameter: Boolean) {
    val local = true
    var localVar: Boolean = false
    val isLocal = true
    val (x, y) = Pair(true, false)
    for (item in listOf(true)) {
    }
    val lambda = { value: Boolean -> value }
    val obj = object {
        val inObject = true
    }
}

class Shadowing {
    class Boolean
    val own = Boolean()
    val ownTyped: Boolean = Boolean()
}

interface Base {
    val base: Boolean
    val fromBase: kotlin.Boolean
}

class Impl(override val base: Boolean) : Base {
    override val fromBase = true
    override val implicitOverride get() = true
}

enum class E(val enumFlag: Boolean) {
    A(true) {
        val inEntry = true
    },
}

data class Dc(val one: Boolean, var two: Boolean? = null, private val three: Boolean = true)

@Suppress("BooleanPropertyNaming")
class Suppressed(val flag: Boolean) {
    val other = true
}

class SuppressedMember {
    @Suppress("BooleanPropertyNaming")
    val flag = true
    @Suppress("BooleanPropertyNaming")
    val nonSuppressed = true
}
