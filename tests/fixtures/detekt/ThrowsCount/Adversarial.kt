package adv

annotation class Ann

fun call(f: Any) = f
fun cond() = true

// ---- anonymous functions and the comments before them ----

val a1 = /** doc */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

val a2 = /* plain */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

val a3 =
    // line above
    fun(x: Int) {
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        throw IllegalArgumentException()
    }

val a4 = call(/* arg */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
})

val a5 = call(
    // in args
    fun(x: Int) {
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        throw IllegalArgumentException()
    },
)

val a6 = @Ann /* c */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

val a7 = /* c */ @Ann fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

val a8 = l@ /* c */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

val a9 = listOf(1).map { /* first */ fun(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
} }

val a10 = run {
    val y = 1 // trailing of y
    // above
    fun(x: Int) {
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        throw IllegalArgumentException()
    }
}

val a11 = fun Int.(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

/** Doc on a named one. */
@Ann
fun /* c */ named(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

fun `back ticked`(x: Int) {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalArgumentException()
}

// ---- what belongs to the function ----

fun inLambdas(x: Int) {
    listOf(1).forEach { throw IllegalStateException() }
    run { run { throw IllegalStateException() } }
    val f = { throw IllegalStateException() }
}

fun inNested(x: Int) {
    fun local() {
        throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }
    val anon = fun() { throw IllegalStateException() }
    throw IllegalStateException()
}

fun inObject() {
    val o = object {
        val p: Int get() = throw IllegalStateException()
        init { throw IllegalStateException() }
        val q: Int = throw IllegalStateException()
        fun m() { throw IllegalStateException() }
    }
}

fun inLocalClass() {
    class L(val v: Int = throw IllegalStateException()) {
        init { throw IllegalStateException() }
        constructor() : this(throw IllegalStateException())
    }
}

fun defaults(a: Int = throw IllegalStateException(), b: Int = throw IllegalStateException(), c: Int = throw IllegalStateException()) {
}

fun expressionBody(x: Int) = when (x) {
    1 -> throw IllegalStateException()
    2 -> throw IllegalStateException()
    else -> throw IllegalStateException()
}

fun nestedThrows() {
    throw throw throw IllegalStateException()
}

fun tryExpr(x: Int): Int {
    val v = try { throw IllegalStateException() } catch (e: Exception) { throw e } finally { throw IllegalStateException() }
    return v
}

fun elvis(x: Int?) {
    val a = x ?: throw IllegalStateException()
    val b = x ?: throw IllegalStateException()
    val c = x ?: throw IllegalStateException()
}

fun inStrings(x: Int?) {
    println("${x ?: throw IllegalStateException()} ${throw IllegalStateException()} ${throw IllegalStateException()}")
}

fun inWhenSubject(x: Int?) {
    when (val y = x ?: throw IllegalStateException()) {
        1 -> throw IllegalStateException()
        else -> throw IllegalStateException()
    }
}

class Members {
    val p: Int
        get() {
            throw IllegalStateException()
            throw IllegalStateException()
            throw IllegalStateException()
        }

    constructor(x: Int) {
        throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    init {
        throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    companion object {
        fun c() {
            throw IllegalStateException()
            throw IllegalStateException()
            throw IllegalStateException()
        }
    }

    override fun toString(): String {
        throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }
}

interface I {
    fun d() {
        throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }
}

enum class En {
    A {
        override fun f() {
            throw IllegalStateException()
            throw IllegalStateException()
            throw IllegalStateException()
        }
    };
    abstract fun f()
}

@Suppress("ThrowsCount")
fun suppressed() {
    throw IllegalStateException()
    throw IllegalStateException()
    throw IllegalStateException()
}

fun labeledStatements() {
    l1@ throw IllegalStateException()
    @Ann throw IllegalStateException()
    (throw IllegalStateException())
}
