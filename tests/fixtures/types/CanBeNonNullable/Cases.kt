package canbenonnull

typealias NullableString = String?

fun requireNotNull(x: Any?) = x

class PropCases {
    private var privVar: String? = "a"
    private var privVarReassignedNull: String? = "a"
    private var privVarReassignedNonNull: String? = "a"
    val pubVal: String? = "a"
    val aliasVal: NullableString = "a"
    var pubVarPrivateSet: String? = "a"
        private set
    var pubVar: String? = "a" // public var -> cannot be non-nullable
    open val openVal: String? = "a"
    val getterVal: String?
        get() = "a"
    val getterNullVal: String?
        get() = if (true) "a" else null
    val blockGetterVal: String?
        get() {
            return "a"
        }
    val delegatedVal: String? by lazy { "a" }
    val delegatedNullVal: String? by lazy { if (true) "a" else null }
    private var uninitPrivateVar: String? = "a"

    fun mutate() {
        privVarReassignedNull = null
        privVarReassignedNonNull = "b"
        pubVarPrivateSet = "c"
        uninitPrivateVar = getPlatformOrNull()
    }

    private fun getPlatformOrNull(): String? = null
}

interface Iface {
    val ifaceVal: String? get() = "a"
}

open class OpenBase {
    open val openMember: String? = "a"
}

fun localProps() {
    val localVal: String? = "hello"
    var localVar: String? = "hello"
    var localVarReassignedNull: String? = "hello"
    localVarReassignedNull = null
    var localVarNoInit: String?
    localVarNoInit = "hello"
    val localWithSafeCall: Int? = ("a" as String?)?.length
    val localUnnecessarySafeCall: Int? = "a"?.length
    println("$localVal $localVar $localVarReassignedNull $localVarNoInit $localWithSafeCall $localUnnecessarySafeCall")
}

// Parameter check cases
fun forcedParams(a: String?, b: String?, c: String?, d: String?, e: NullableString) {
    val x = a!!
    kotlin.requireNotNull(b)
    kotlin.checkNotNull(c)
    requireNotNull(d) // shadowed local requireNotNull -> still matches name in detekt!
    val y = e!! // typealias is NOT KtNullableType!
    println("$x $y")
}

fun earlyReturn(a: String?, b: String?, c: String?) {
    if (a == null) return
    println(a.length)

    if (b == null) {
        return
    }
    println(b.length)

    // Not first statement -> isNullCheckReturnsUnit NOT set unless other condition triggers
    println(1)
    if (c == null) return
    println(c.length)
}

fun singleExpr(a: String?, b: String?, c: String?, d: String?, e: String?, f: String?) {
    if (a != null) {
        println(a.length)
    }
    if (b != null) {
        println(b.length)
    } else {
        println("null")
    }
    if (c == null) {
        println("null")
    } else {
        println(c.length)
    }
    // Single expr without null check -> safe call sets isNonNullChecked
    runSingle(d)
    // Elvis sets isNullChecked -> cancels singleExpr
    e?.length ?: 0
    // Dot qualified on Any? extension sets isNullChecked
    f.toString()
    f?.length
}

fun runSingle(d: String?) {
    d?.length
}

fun singleExprWithReturn(d: String?) {
    d?.length
    return
}

fun whenCases(a: String?, b: String?, c: String?) {
    when (a) {
        null -> println("null")
        else -> println(a.length)
    }
    when (b) {
        is String -> println(b.length)
    }
    when {
        c != null -> println(c.length)
    }
}

open class BaseFn {
    open fun f(a: String?) {
        println(a!!)
    }
}

class SubFn : BaseFn() {
    override fun f(a: String?) {
        println(a!!)
    }
}

@Suppress("CanBeNonNullable")
fun suppressed(a: String?) = a!!
