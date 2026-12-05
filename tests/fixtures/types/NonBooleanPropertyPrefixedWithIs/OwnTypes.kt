package own.types

import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.flow.StateFlow

typealias Flag = Boolean
typealias Count = Int
typealias Names = List<String>
typealias Provider<T> = () -> T
typealias Wrapper<T> = T

class Generic<T>(val value: T)
class Two<A, B>

class Outer {
    class Nested
    inner class Inner
}

class Types(
    val isFlag: Flag,
    val isCount: Count,
    val isNames: Names,
    val isWrapped: Wrapper<Boolean>,
    val isWrappedInt: Wrapper<Int>,
    val isProvider: Provider<Boolean>,
    val isProviderInt: Provider<Int>,
    val isUnit: () -> Unit,
    val isSuspend: suspend () -> Boolean,
    val isSuspendInt: suspend () -> Int,
    val isReceiver: String.() -> Boolean,
    val isNullableFn: (() -> Boolean)?,
    val isNullableFnInt: (() -> Int)?,
    val isNullableInt: Int?,
    val isGeneric: Generic<Boolean>,
    val isGenericInt: Generic<Int>,
    val isTwo: Two<Boolean, Boolean>,
    val isStar: Generic<*>,
    val isNested: Outer.Nested,
    val isInner: Outer.Inner,
    val isArray: Array<Boolean>,
    val isBooleanArray: BooleanArray,
    val isAtomic: AtomicBoolean,
    val isFlow: StateFlow<Boolean>,
    val isFlowNullable: StateFlow<Boolean?>,
    val isFlowOfInt: StateFlow<Int>,
    val isFlowFn: () -> StateFlow<Boolean>,
    val isFlowAlias: StateFlow<Flag>,
    val isFlowFlow: StateFlow<StateFlow<Boolean>>,
    val isAtomicList: List<AtomicBoolean>,
    val isLower: Int,
    val issue: Int,
    val is_underscore: Int,
    val isÄnder: Int,
    val `isQuoted`: Int,
    val `is quoted`: Int,
    val IsUpper: Int,
    isPlain: Int,
    vararg val isVararg: Int,
) {
    val isLiteral = 1
    val isString = "a"
    val isComparison = 1 < 2
    val isList = listOf(1)
    val isLazy by lazy { 1 }
    val isLazyTyped: Int by lazy { 1 }
    val isGetter get() = "a"
    val isGetterTyped: Int get() = 1
    val isUnknown = unknownThing()
    val isUnknownTyped: Unknown = unknownThing()
    val isNullLiteral = null
    val isAny: Any = 1
    val isNothing: Nothing? = null
    val isDouble = 1.0
    val isLong = 1L
    val isChar = 'a'
    val isFunction = { 1 }
    val isFunctionRef = ::String
    val isObject = object {}
    val isNew = Outer()
    val isCopy = Generic(1)
    val isSystem = System.getProperty("a")
    val isJavaBoolean = java.lang.Boolean.TRUE
    val isJavaInt = Integer.valueOf(1)
    val isOverridden: Int = 1
    override fun toString() = ""

    companion object {
        const val isConst = 1
        val isInCompanion = 1
    }
}

val isTop = 1
val String.isExtension: Int get() = 1

fun locals(isParameter: Int) {
    val isLocal = 1
    val isLocalBoolean = true
    val (isX, isY) = Pair(1, 2)
}

interface Base {
    val isBase: Int
}

class Impl(override val isBase: Int) : Base

@Suppress("NonBooleanPropertyPrefixedWithIs")
class Suppressed(val isFlag: Int)

class SuppressedMember {
    @Suppress("NonBooleanPropertyPrefixedWithIs")
    val isFlag = 1
    val isOther = 1
}

class Shadowing {
    class Boolean
    val isOwn = Boolean()
    val isOwnTyped: Boolean = Boolean()
}

/**
 * Documented.
 */
@Deprecated("x")
val isDocumented = 1
