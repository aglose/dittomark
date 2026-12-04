package probe

class A /** @deprecated ctor a */ constructor(val x: Int)

class B private /** @deprecated ctor b */ constructor()

class C {
    /** @deprecated init */
    init {
        println()
    }

    val p = 1 /** @deprecated after initializer */
        get() = field

    val q: Int
        /** @deprecated getter */
        get() = 1

    /** @deprecated two */ /** @deprecated three */
    fun twoDocs() {}

    fun /** @deprecated after fun keyword */ afterFun() {}

    fun afterName /** @deprecated after name */ () {}

    fun inType(a: /** @deprecated in type */ Int) {}

    fun </** @deprecated type param */ T> typeParam() {}

    /** @deprecated companion */
    companion object

    /** @deprecated dangling at end of body */
}

enum class E {
    A, /** @deprecated second entry */ B,
    /** @deprecated third entry */
    C
}

val l1 = { /** @deprecated empty params */ -> 1 }
val l2 = { a: Int, /** @deprecated second lambda param */ b: Int -> a + b }
val l3 = { /** @deprecated only statement */ }

/** @deprecated typealias */
typealias TA = Int

fun g() {
    when (/** @deprecated when subject */ val s = 1) {
        else -> s
    }
    val anon = /** @deprecated anon fun */ fun() {}
    val obj = object {
        /** @deprecated object literal member */
        val m = 1
    }
}

@Suppress("x")
/** @deprecated after annotation */
fun annotated() {}

public /** @deprecated between modifiers */ fun modifiers() {}

/** @deprecated class with body
 * second line.
 */
class D

/**
 * @deprecated twice
 * @deprecated
 */
fun twice() {}

/**
 * Text
 * ```
 * @deprecated in code
 * ```
 *     @deprecated indented code
 * `@deprecated span`
 */
fun inCode() {}

/**
 * Some text @deprecated inline
 */
fun inline() {}

/**
 * @property x
 * @deprecated in property section
 * @constructor ctor
 * @deprecated in constructor section
 */
class F(val x: Int)

/** @DEPRECATED upper */
fun upper() {}
