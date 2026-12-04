package cases

const val MY_NAME_8 = "Artur"
const val MYNAME = "Artur"

const val MyNAME = "Artur"
const val name = "Artur"
const val nAme = "Artur"
private const val _nAme = "Artur"
const val serialVersionUID = 42L

val String._foo get() = "foo"

val name2 = "Artur"
val nAme8 = "Artur"
private val _name = "Artur"
val serialVersionUID2 = 42L
val MY_NAME = "Artur"
val MYNAME2 = "Artur"
val MyNAME2 = "Artur"
private val NAME = "Artur"
val s_d_d_1 = listOf("")
private val INTERNAL_VERSION = "1.0.0"

val _nAme2 = "Artur"
private val __NAME = "Artur"

class Foo {
    val __baz = ""

    companion object {
        const val __bar = ""
        val __foo = ""
    }
}

// Beyond the Spec.
private const val _PRIVATE_CONST = 1
private const val PRIVATE_CONST = 1
internal const val internalConst = 1
public const val A = 1
const val A1_ = 1
const val _A = 1
const val `BACK_TICK` = 1
const val `back tick` = 1
const val ÜBER = 1
const val lowerCaseConst = ""

internal val _internal = 1
public val _public = 1
var _mutable = 1
lateinit var _late: String
private var _privateVar = 1
private var __privateVar = 1
private val `_ticked` = 1
private val `__ticked` = 1
val `with space` = 1
val ünï = 1
val x1 = 1
val X = 1
val `1x` = 1

val Int._extension: Int get() = this
private val Int.__privateExtension: Int get() = this
val <T> List<T>._genericExtension: Int get() = size
val <T : Any> T?._nullableReceiver: Int get() = 1
const val String._CONST_EXT = 1
val (() -> Unit)._functionReceiver: Int get() = 1

/** Documented. */
val _documented = 1

// Commented.
@JvmField
val _annotated = 1

@Suppress("TopLevelPropertyNaming")
val _suppressed = 1

@Suppress("naming")
val _suppressedBySet = 1

@Suppress("PropertyName")
val _notAnAlias = 1

val _withGetter: Int
    get() {
        val _local = 1
        return _local
    }

val _delegated by lazy { 1 }

val (_destructuredA, _destructuredB) = 1 to 2

fun function() {
    val _local = 1
    const val _localConst = 1
}

object Obj {
    val _inObject = 1
    const val _constInObject = 1
}

val holder = object {
    val _inLiteral = 1
}
