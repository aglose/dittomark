@file:Suppress("UNUSED")

package adversarial

import kotlin.properties.Delegates

annotation class Ann(val value: String = "")

val _public = 1
val __public = 1
private val _private = 1
private val __private = 1
private val _1 = 1
private val `_` = 1
private val _ = 1
val _ = 1
val `_` = 1
internal val _internal = 1
public val _explicitPublic = 1
const val lowerConst = 1
const val Upper_Const = 1
const val UPPER_CONST_1 = 1
const val _UPPER = 1
const val U = 1
const val `UPPER TICK` = 1
const val `TICKED` = 1
private const val private_const = 1
private const val _PRIVATE_CONST = 1
const private val const_private = 1
internal const val internal_const = 1
@JvmField val _jvmField = 1
@Ann("private") val _annotatedPrivate = 1
@Ann("const") val annotated_const = 1
@get:Ann private val __useSite = 1
@Ann private @Ann("x") val __mixed = 1
private
val __splitModifier = 1
const
val split_const = 1
lateinit var _late: String
var _observed: Int by Delegates.observable(0) { _, _, _ -> }
var _privateSetter = 1
    private set
val _privateGetter: Int
    private get() = 1
val é = 1
val aé = 1
val `a b` = 1
val a = 1
val a_ = 1
val a1_B2 = 1
val `1a` = 1
val Inner = 1; val _second = 2; private val __third = 3; const val fourth = 4

// Extension properties are not checked, however the receiver is written.
val String._extension: Int get() = 1
private val String.__privateExtension: Int get() = 1
val <T> T._genericExtension: Int get() = 1
val <T : Any> List<T>._boundedExtension: Int get() = 1
val (String)._parenExtension: Int get() = 1
val String?._nullableExtension: Int get() = 1
val (() -> Unit)._functionExtension: Int get() = 1
val (suspend (Int) -> Unit)?._suspendFunctionExtension: Int get() = 1
val Map<String, List<Int>>._mapExtension: Int get() = 1
val Map.Entry<String, Int>._entryExtension: Int get() = 1
val kotlin.String._qualifiedExtension: Int get() = 1
val @Ann String._annotatedExtension: Int get() = 1
val String.Companion._companionExtension: Int get() = 1
val Array<out String>._projectionExtension: Int get() = 1
val Array<*>._starExtension: Int get() = 1
var String._mutableExtension: Int
    get() = 1
    set(value) {}

// Not extensions.
val <T> _generic: List<T> get() = emptyList()
val _functionTyped: String.() -> Unit = {}
val _getterOnly get() = 1
val _typed: Map<String, Int> = emptyMap()

/** KDoc. */
val _documented = 1

// comment
@Ann
/* block */ val _commented = 1

@Suppress("TopLevelPropertyNaming") val _suppressed = 1
@Suppress("naming") val _suppressedSet = 1
@Suppress("VariableNaming") val _suppressedOther = 1
@Suppress("PropertyName") val _suppressedOtherAlias = 1
@Suppress("TopLevelPropertyName") val _suppressedNoSuchAlias = 1

val (_destructuredA, _destructuredB) = 1 to 2

val inInitializer = run {
    val _inInitializer = 1
    _inInitializer
}

fun function() {
    val _local = 1
}

class Host {
    val _member = 1

    companion object {
        val _companion = 1
        const val member_const = 1
    }
}

object Singleton {
    val _object = 1
    const val object_const = 1
}

expect val _expected: Int
actual val _actual: Int = 1
external val _external: Int
inline val _inline: Int get() = 1
